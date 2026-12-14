use crate::support::integration_context::IntegrationContext;
use sandbox_api::executions::application::use_cases::record_execution_result::RecordExecutionResult;
use sandbox_api::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use sandbox_api::executions::domain::execution::model::execution::execution_state::ExecutionState;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn result_redelivery_is_idempotent_and_cannot_replace_the_original() {
    let context = IntegrationContext::new().await;
    let id = context.create("session").await.id();
    let record = RecordExecutionResult::new(context.repository.clone());
    let result = ExecutionResult {
        stdout: "42\n".into(),
        stderr: String::new(),
        exit_code: 0,
    };
    assert!(
        record
            .execute(id, "other", 1, result.clone())
            .await
            .is_err()
    );
    assert!(
        record
            .execute(id, "session", 2, result.clone())
            .await
            .is_err()
    );
    for _ in 0..2 {
        record
            .execute(id, "session", 1, result.clone())
            .await
            .unwrap();
    }
    let changed = ExecutionResult {
        exit_code: 1,
        ..result.clone()
    };
    assert!(record.execute(id, "session", 1, changed).await.is_err());
    let saved = context.repository.find(id).await.unwrap().unwrap();
    assert_eq!(saved.revision(), 2);
    assert_eq!(saved.state(), &ExecutionState::Succeeded(result));
    context.finish().await;
}
