use sandbox_api::bootstrap::router;
use sandbox_api::error::Error;
use sandbox_api::executions::infrastructure::db::connect::connect;
use sandbox_api::executions::infrastructure::db::repository::postgres_execution_repository::PostgresExecutionRepository;
use sandbox_api::settings::api_settings::ApiSettings;
use sandbox_api::shutdown::shutdown;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let settings = ApiSettings::load()?;
    let db = connect(&settings.database_url).await?;
    let listener = TcpListener::bind(settings.api_bind).await?;
    println!(
        "Execution API listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(
        listener,
        router(Arc::new(PostgresExecutionRepository::new(db))),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}
