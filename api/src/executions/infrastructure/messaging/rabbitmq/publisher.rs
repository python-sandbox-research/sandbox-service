use crate::error::Error;
use crate::executions::infrastructure::db::model::outbox;
use crate::executions::infrastructure::messaging::rabbitmq::result_consumer::ResultConsumer;
use lapin::Confirmation;
use lapin::options::{BasicPublishOptions, ConfirmSelectOptions, QueueDeclareOptions};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{BasicProperties, Channel, Connection, ConnectionProperties};
use std::time::Duration;
use tokio::time::timeout;

pub struct RabbitPublisher {
    _connection: Connection,
    channel: Channel,
    queue: String,
}

impl RabbitPublisher {
    pub fn result_consumer(&self) -> ResultConsumer {
        ResultConsumer {
            channel: self.channel.clone(),
            queue: format!("{}.results", self.queue),
        }
    }

    pub async fn connect(url: &str, queue: &str) -> Result<Self, Error> {
        timeout(Duration::from_secs(10), async {
            let connection = Connection::connect(url, ConnectionProperties::default()).await?;
            let channel = connection.create_channel().await?;
            let mut arguments = FieldTable::default();
            arguments.insert(
                "x-queue-type".into(),
                AMQPValue::LongString("quorum".into()),
            );
            channel
                .queue_declare(
                    queue.into(),
                    QueueDeclareOptions {
                        durable: true,
                        ..Default::default()
                    },
                    arguments,
                )
                .await?;
            channel
                .confirm_select(ConfirmSelectOptions::default())
                .await?;
            Ok::<_, Error>(Self {
                _connection: connection,
                channel,
                queue: queue.to_owned(),
            })
        })
        .await?
    }

    pub async fn publish(&self, message: &outbox::Model) -> Result<(), Error> {
        let payload = serde_json::to_vec(&message.payload)?;
        let confirmation = timeout(Duration::from_secs(10), async {
            self.channel
                .basic_publish(
                    "".into(),
                    self.queue.clone().into(),
                    BasicPublishOptions {
                        mandatory: true,
                        ..Default::default()
                    },
                    &payload,
                    BasicProperties::default()
                        .with_delivery_mode(2)
                        .with_content_type("application/json".into())
                        .with_type("execution.run.v2".into())
                        .with_message_id(message.execution_id.to_string().into())
                        .with_correlation_id(message.session_id.clone().into()),
                )
                .await?
                .await
        })
        .await??;
        match confirmation {
            Confirmation::Ack(None) => Ok(()),
            _ => Err(std::io::Error::other("RabbitMQ did not confirm a routed message").into()),
        }
    }
}
