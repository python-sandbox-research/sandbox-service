use sandbox_api::error::Error;
use sandbox_api::executions::infrastructure::db::connect::connect;
use sandbox_api::executions::infrastructure::messaging::rabbitmq::publisher::RabbitPublisher;
use sandbox_api::executions::infrastructure::outbox::poller::OutboxPoller;
use sandbox_api::settings::outbox_settings::OutboxSettings;
use std::time::Duration;
use tokio::time::sleep;

pub(super) async fn bootstrap(settings: OutboxSettings) -> Result<(), Error> {
    let db = connect(&settings.database_url).await?;
    loop {
        match RabbitPublisher::connect(&settings.amqp_url, &settings.execution_queue).await {
            Ok(publisher) => {
                let poller = OutboxPoller::new(db.clone(), publisher);
                if let Err(error) = poller.run().await {
                    eprintln!("Outbox publish failed; will retry: {error}");
                }
            }
            Err(error) => eprintln!("RabbitMQ connection failed; will retry: {error}"),
        }
        sleep(Duration::from_secs(1)).await;
    }
}
