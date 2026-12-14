use crate::support::integration_context::IntegrationContext;
use crate::support::submit::submit;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::code::common::runtime::Runtime;
use sandbox_api::executions::domain::execution::model::code::common::source_code::SourceCode;
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn repository_preserves_identity_and_rejects_changes_to_code_and_runtime() {
    let context = IntegrationContext::new().await;
    let repository = context.repository.clone();
    let (execution, second) = tokio::join!(
        submit(repository.clone(), "session-1", "print(42)"),
        submit(repository.clone(), "session-1", "print(99)"),
    );
    let id = execution.id();
    assert_ne!(id, second.id());
    assert_eq!(
        repository.find(second.id()).await.unwrap().unwrap().code(),
        second.code()
    );
    for (code, version) in [("print(99)", "3.15"), ("print(42)", "3.14")] {
        let mut altered = Execution::queue(
            id,
            execution.session_id().clone(),
            execution.step_number(),
            SourceCode::new(code.into()).unwrap(),
            Runtime::new("python", version).unwrap(),
        );
        altered.start().unwrap();
        assert_eq!(
            repository.save(altered, 0).await,
            Err(RepositoryError::Conflict)
        );
    }
    assert!(
        repository
            .find(ExecutionId::new(uuid::uuid!("39256133-5c27-81fe-a767-3a4dea90b1e6")).unwrap())
            .await
            .unwrap()
            .is_none()
    );
    context.finish().await;
}
