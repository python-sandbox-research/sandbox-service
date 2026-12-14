use crate::migrations::migrator::Migrator;
use crate::support::submit::submit;
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::infrastructure::db::repository::postgres_execution_repository::PostgresExecutionRepository;
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct IntegrationContext {
    pub db: DatabaseConnection,
    pub repository: PostgresExecutionRepository,
    pub schema: String,
    options: ConnectOptions,
    admin: DatabaseConnection,
}

impl IntegrationContext {
    pub async fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let schema = format!(
            "sandbox_test_{}_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
        let mut options = ConnectOptions::new(url);
        options.max_connections(5).sqlx_logging(false);
        let admin = Database::connect(options.clone()).await.unwrap();
        admin
            .execute_unprepared(&format!("CREATE SCHEMA {schema}"))
            .await
            .unwrap();
        options.set_schema_search_path(schema.clone());
        let db = Database::connect(options.clone()).await.unwrap();
        Migrator::apply(&db).await.unwrap();
        let repository = PostgresExecutionRepository::new(db.clone());
        Self {
            db,
            repository,
            schema,
            options,
            admin,
        }
    }

    pub async fn create(&self, session: &str) -> Execution {
        submit(self.repository.clone(), session, "print(42)").await
    }

    pub async fn reconnect(&self) -> DatabaseConnection {
        Database::connect(self.options.clone()).await.unwrap()
    }

    pub fn router(&self) -> axum::Router {
        sandbox_api::bootstrap::router(self.repository.clone())
    }

    pub async fn finish(self) {
        self.db.close().await.unwrap();
        self.admin
            .execute_unprepared(&format!("DROP SCHEMA {} CASCADE", self.schema))
            .await
            .unwrap();
        self.admin.close().await.unwrap();
    }
}
