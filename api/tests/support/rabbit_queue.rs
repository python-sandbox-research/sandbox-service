use crate::support::integration_context::IntegrationContext;
use lapin::options::{BasicAckOptions, BasicGetOptions, QueueDeleteOptions};
use lapin::{Channel, Connection, ConnectionProperties};
use sandbox_api::executions::infrastructure::messaging::rabbitmq::publisher::RabbitPublisher;
use sandbox_api::executions::infrastructure::outbox::poller::OutboxPoller;
use sea_orm::DatabaseConnection;
use serde_json::Value;

pub struct RabbitQueue {
    pub channel: Channel,
    pub name: String,
    connection: Connection,
    amqp_url: String,
}

impl RabbitQueue {
    pub async fn new(context: &IntegrationContext) -> Self {
        let amqp_url = std::env::var("TEST_AMQP_URL").expect("TEST_AMQP_URL is required");
        let connection = Connection::connect(&amqp_url, ConnectionProperties::default())
            .await
            .unwrap();
        let channel = connection.create_channel().await.unwrap();
        Self {
            channel,
            name: context.schema.clone(),
            connection,
            amqp_url,
        }
    }

    pub async fn poller(&self, db: &DatabaseConnection) -> OutboxPoller {
        let publisher = RabbitPublisher::connect(&self.amqp_url, &self.name)
            .await
            .unwrap();
        OutboxPoller::new(db.clone(), publisher)
    }

    pub async fn receive(&self) -> Value {
        let message = self
            .channel
            .basic_get(self.name.clone().into(), BasicGetOptions::default())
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
            .queue_delete(self.name.clone().into(), QueueDeleteOptions::default())
            .await
            .unwrap();
        self.connection
            .close(200, "test finished".into())
            .await
            .unwrap();
    }
}
