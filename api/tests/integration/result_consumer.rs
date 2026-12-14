use crate::support::integration_context::IntegrationContext;
use crate::support::rabbit_queue::RabbitQueue;
use lapin::BasicProperties;
use lapin::options::BasicPublishOptions;
use sandbox_api::executions::application::use_cases::record_execution_result::RecordExecutionResult;
use sandbox_api::executions::domain::execution::model::execution::execution_state::ExecutionState;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use sandbox_api::executions::infrastructure::messaging::rabbitmq::result_consumer::ResultConsumer;
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ; run make test"]
async fn consumer_starts_without_a_publisher_and_handles_results_after_invalid_data() {
    let context = IntegrationContext::new().await;
    let id = context.create("session").await.id();
    let mut queue = RabbitQueue::new(&context).await;
    let consumer = ResultConsumer::connect(
        &std::env::var("TEST_AMQP_URL").unwrap(),
        &queue.name,
        RecordExecutionResult::new(context.repository.clone()),
    )
    .await
    .unwrap();
    queue.name.push_str(".results");
    let payload = serde_json::to_vec(&serde_json::json!({
        "execution_id": id.get(), "session_id": "session", "step_number": 1,
        "stdout": "42", "stderr": "", "exit_code": 0
    }))
    .unwrap();
    for body in [b"invalid".as_slice(), &payload] {
        queue
            .channel
            .basic_publish(
                "".into(),
                queue.name.clone().into(),
                BasicPublishOptions::default(),
                body,
                BasicProperties::default()
                    .with_type("execution.result.v1".into())
                    .with_message_id(id.get().to_string().into()),
            )
            .await
            .unwrap()
            .await
            .unwrap();
    }
    tokio::select! {
        result = consumer.run() => panic!("consumer stopped: {result:?}"),
        result = timeout(Duration::from_secs(5), async {
            loop {
                let execution = context.repository.find(id).await.unwrap().unwrap();
                if let ExecutionState::Succeeded(result) = execution.state() {
                    assert_eq!(result.stdout, "42");
                    return;
                }
                sleep(Duration::from_millis(20)).await;
            }
        }) => result.unwrap(),
    }
    queue.finish().await;
    context.finish().await;
}
