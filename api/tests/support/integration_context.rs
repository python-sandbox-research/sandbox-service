use crate::migrations::migrator::Migrator;
use crate::support::submit::submit;
use lapin::options::{BasicAckOptions, BasicGetOptions, QueueDeleteOptions};
use lapin::{Channel, Connection, ConnectionProperties};
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::infrastructure::db::repository::postgres_execution_repository::PostgresExecutionRepository;
use sandbox_api::executions::infrastructure::messaging::rabbitmq::publisher::RabbitPublisher;
use sandbox_api::executions::infrastructure::outbox::poller::OutboxPoller;
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection};
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct IntegrationContext {
    pub db: DatabaseConnection,
    pub repository: PostgresExecutionRepository,
    pub channel: Channel,
    pub queue: String,
    options: ConnectOptions,
    admin: DatabaseConnection,
    connection: Connection,
    amqp_url: String,
}

impl IntegrationContext {
    pub async fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let queue = format!(
            "sandbox_test_{}_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
        let amqp_url = std::env::var("TEST_AMQP_URL").expect("TEST_AMQP_URL is required");
        let mut options = ConnectOptions::new(url);
        options.max_connections(5).sqlx_logging(false);
        let admin = Database::connect(options.clone()).await.unwrap();
        admin
            .execute_unprepared(&format!("CREATE SCHEMA {queue}"))
            .await
            .unwrap();
        options.set_schema_search_path(queue.clone());
        let db = Database::connect(options.clone()).await.unwrap();
        Migrator::apply(&db).await.unwrap();
        let connection = Connection::connect(&amqp_url, ConnectionProperties::default())
            .await
            .unwrap();
        let channel = connection.create_channel().await.unwrap();
        let repository = PostgresExecutionRepository::new(db.clone());
        Self {
            db,
            repository,
            channel,
            queue,
            options,
            admin,
            connection,
            amqp_url,
        }
    }

    pub async fn create(&self, session: &str) -> Execution {
        submit(Arc::new(self.repository.clone()), session, "print(42)").await
    }

    pub async fn reconnect(&self) -> DatabaseConnection {
        Database::connect(self.options.clone()).await.unwrap()
    }

    pub async fn poller(&self) -> OutboxPoller {
        let publisher = RabbitPublisher::connect(&self.amqp_url, &self.queue)
            .await
            .unwrap();
        OutboxPoller::new(self.db.clone(), publisher)
    }

    pub async fn receive(&self) -> Value {
        let message = self
            .channel
            .basic_get(self.queue.clone().into(), BasicGetOptions::default())
            .await
            .unwrap()
            .expect("a confirmed message must be available");
        let payload: Value = serde_json::from_slice(&message.data).unwrap();
        assert_eq!(
            message.properties.kind().as_ref().unwrap().as_str(),
            "execution.run.v2"
        );
        assert_eq!(message.properties.delivery_mode(), &Some(2));
        assert_eq!(
            message.properties.message_id().as_ref().unwrap().as_str(),
            payload["message_id"].as_str().unwrap()
        );
        assert_eq!(
            message
                .properties
                .correlation_id()
                .as_ref()
                .unwrap()
                .as_str(),
            payload["session_id"].as_str().unwrap()
        );
        message.ack(BasicAckOptions::default()).await.unwrap();
        payload
    }

    pub async fn finish(self) {
        self.channel
            .queue_delete(self.queue.clone().into(), QueueDeleteOptions::default())
            .await
            .unwrap();
        self.connection
            .close(200, "test finished".into())
            .await
            .unwrap();
        self.db.close().await.unwrap();
        self.admin
            .execute_unprepared(&format!("DROP SCHEMA {} CASCADE", self.queue))
            .await
            .unwrap();
        self.admin.close().await.unwrap();
    }
}
