use sandbox_api::error::Error;
use sandbox_api::executions::infrastructure::db::connect::connect;
use sandbox_api::executions::infrastructure::outbox::poller::OutboxPoller;
use sandbox_api::settings::outbox_settings::OutboxSettings;
use sandbox_api::shutdown::shutdown;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let settings = OutboxSettings::load()?;
    let db = connect(&settings.database_url).await?;
    tokio::select! {
        _ = OutboxPoller::run(db, &settings.amqp_url, &settings.execution_queue) => {},
        _ = shutdown() => {},
    }
    Ok(())
}
