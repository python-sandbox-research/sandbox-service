use crate::error::Error;
use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::use_cases::record_execution_result::RecordExecutionResult;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::infrastructure::messaging::dto::execution_finished::ExecutionFinished;
use futures_util::StreamExt;
use lapin::Channel;
use lapin::message::Delivery;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicQosOptions, BasicRejectOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};

pub struct ResultConsumer {
    pub channel: Channel,
    pub queue: String,
}

impl ResultConsumer {
    pub async fn run(
        &self,
        record: RecordExecutionResult<impl ExecutionRepository>,
    ) -> Result<(), Error> {
        let mut arguments = FieldTable::default();
        arguments.insert(
            "x-queue-type".into(),
            AMQPValue::LongString("quorum".into()),
        );
        self.channel
            .queue_declare(
                self.queue.clone().into(),
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                arguments,
            )
            .await?;
        self.channel
            .basic_qos(1, BasicQosOptions::default())
            .await?;
        let mut consumer = self
            .channel
            .basic_consume(
                self.queue.clone().into(),
                "".into(),
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await?;
        while let Some(delivery) = consumer.next().await {
            let delivery = delivery?;
            let Some((id, message)) = Self::decode(&delivery) else {
                delivery
                    .reject(BasicRejectOptions { requeue: false })
                    .await?;
                continue;
            };
            let result = ExecutionResult {
                stdout: message.stdout,
                stderr: message.stderr,
                exit_code: message.exit_code,
            };
            match record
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
        }
        Err("Result consumer cancelled".into())
    }

    fn decode(delivery: &Delivery) -> Option<(ExecutionId, ExecutionFinished)> {
        if delivery.data.len() > 1024 * 1024
            || delivery.properties.kind().as_ref()?.as_str() != "execution.result.v1"
        {
            return None;
        }
        let message: ExecutionFinished = serde_json::from_slice(&delivery.data).ok()?;
        let id = ExecutionId::new(message.execution_id)?;
        if delivery.properties.message_id().as_ref()?.as_str() != message.execution_id.to_string()
            || message.stdout.contains('\0')
            || message.stderr.contains('\0')
        {
            return None;
        }
        Some((id, message))
    }
}
