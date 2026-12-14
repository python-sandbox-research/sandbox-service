use crate::error::Error;
use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::use_cases::record_execution_result::RecordExecutionResult;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::infrastructure::messaging::dto::execution_finished::ExecutionFinished;
use futures_util::StreamExt;
use lapin::message::Delivery;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicQosOptions, BasicRejectOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{Channel, Connection, ConnectionProperties, Consumer};
use std::time::Duration;
use tokio::time::timeout;

pub struct ResultConsumer<R> {
    _connection: Connection,
    _channel: Channel,
    consumer: Consumer,
    record: RecordExecutionResult<R>,
}

impl<R: ExecutionRepository> ResultConsumer<R> {
    pub async fn connect(
        url: &str,
        execution_queue: &str,
        record: RecordExecutionResult<R>,
    ) -> Result<Self, Error> {
        timeout(Duration::from_secs(10), async {
            let connection = Connection::connect(url, ConnectionProperties::default()).await?;
            let channel = connection.create_channel().await?;
            let consumer = Self::subscribe(&channel, execution_queue).await?;
            Ok(Self {
                _connection: connection,
                _channel: channel,
                consumer,
                record,
            })
        })
        .await?
    }

    async fn subscribe(channel: &Channel, execution_queue: &str) -> Result<Consumer, Error> {
        let queue = format!("{execution_queue}.results");
        let mut arguments = FieldTable::default();
        arguments.insert(
            "x-queue-type".into(),
            AMQPValue::LongString("quorum".into()),
        );
        channel
            .queue_declare(
                queue.clone().into(),
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                arguments,
            )
            .await?;
        channel.basic_qos(1, BasicQosOptions::default()).await?;
        Ok(channel
            .basic_consume(
                queue.into(),
                "".into(),
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await?)
    }

    pub async fn run(mut self) -> Result<(), Error> {
        while let Some(delivery) = self.consumer.next().await {
            self.handle_delivery(delivery?).await?;
        }
        Err("Result consumer cancelled".into())
    }

    async fn handle_delivery(&self, delivery: Delivery) -> Result<(), Error> {
        let Some((id, message)) = ExecutionFinished::decode(&delivery) else {
            delivery
                .reject(BasicRejectOptions { requeue: false })
                .await?;
            return Ok(());
        };
        let result = ExecutionResult {
            stdout: message.stdout,
            stderr: message.stderr,
            exit_code: message.exit_code,
        };
        match self
            .record
            .execute(id, &message.session_id, message.step_number, result)
            .await
        {
            Ok(()) => {
                delivery.ack(BasicAckOptions::default()).await?;
            }
            Err(error @ ApplicationError::Repository(RepositoryError::Unavailable)) => {
                return Err(error.into());
            }
            Err(error) => {
                eprintln!("Rejected result for {}: {error}", id.get());
                delivery
                    .reject(BasicRejectOptions { requeue: false })
                    .await?;
            }
        }
        Ok(())
    }
}
