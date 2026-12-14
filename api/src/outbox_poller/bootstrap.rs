use sandbox_api::error::Error;
use sandbox_api::executions::application::use_cases::record_execution_result::RecordExecutionResult;
use sandbox_api::executions::infrastructure::db::connect::connect;
use sandbox_api::executions::infrastructure::db::repository::postgres_execution_repository::PostgresExecutionRepository;
use sandbox_api::executions::infrastructure::messaging::rabbitmq::publisher::RabbitPublisher;
use sandbox_api::executions::infrastructure::messaging::rabbitmq::result_consumer::ResultConsumer;
use sandbox_api::executions::infrastructure::outbox::poller::OutboxPoller;
use sandbox_api::settings::outbox_settings::OutboxSettings;
use std::time::Duration;
use tokio::time::sleep;

pub async fn bootstrap(settings: OutboxSettings) -> Result<(), Error> {
    let db = connect(&settings.database_url).await?;
    loop {
        let record = RecordExecutionResult::new(PostgresExecutionRepository::new(db.clone()));
        let connections = tokio::try_join!(
            RabbitPublisher::connect(&settings.amqp_url, &settings.execution_queue),
            ResultConsumer::connect(&settings.amqp_url, &settings.execution_queue, record),
        );
        match connections {
            Ok((publisher, consumer)) => {
                let poller = OutboxPoller::new(db.clone(), publisher);
                let result = tokio::select! {
                    result = poller.run() => result,
                    result = consumer.run() => result,
                };
                if let Err(error) = result {
                    eprintln!("API messaging failed, will retry: {error}");
                }
            }
            Err(error) => eprintln!("RabbitMQ connection failed; will retry: {error}"),
        }
        sleep(Duration::from_secs(1)).await;
    }
}
