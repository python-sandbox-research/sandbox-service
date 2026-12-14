use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use std::sync::Arc;

use crate::support::in_memory_execution_repository::InMemoryExecutionRepository;
use sandbox_api::executions::application::application_error::ApplicationError;
use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::use_cases::get_execution::GetExecution;
use sandbox_api::executions::application::use_cases::submit_execution::SubmitExecution;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::code::common::runtime::Runtime;
use sandbox_api::executions::domain::execution::model::code::common::source_code::SourceCode;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::model::execution::execution_state::ExecutionState;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;

#[tokio::test]
async fn use_cases_register_and_read_from_the_same_repository() {
    let repository = Arc::new(InMemoryExecutionRepository::default());
    let submit = SubmitExecution::new(repository.clone());
    let get = GetExecution::new(repository.clone());
    let id = ExecutionId::new(uuid::uuid!("39256133-5c27-81fe-a767-3a4dea90b1e6")).unwrap();
    assert!(matches!(
        get.execute(id).await,
        Err(ApplicationError::Repository(RepositoryError::NotFound))
    ));
    let view = submit
        .execute(SubmitExecutionCommand {
            session_id: SessionId::new("session-1".into()).unwrap(),
            code: SourceCode::new("print(42)".into()).unwrap(),
            runtime: Runtime::new("python", "3.15").unwrap(),
        })
        .await
        .unwrap();
    let id = ExecutionId::new(view.id).unwrap();
    assert_eq!(view.language, "python");
    assert_eq!(view.version, "3.15");
    assert_eq!(view.state, ExecutionState::Queued);
    assert_eq!(
        get.clone().execute(id).await.unwrap().state,
        ExecutionState::Queued
    );
    assert_eq!(
        repository.find(id).await.unwrap().unwrap().code().as_str(),
        "print(42)"
    );
    let messages = repository.outbox().await;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].id(), id);
    assert_eq!(messages[0].session_id().as_str(), "session-1");
    assert_eq!(messages[0].step_number().get(), 1);
    assert_eq!(messages[0].code().as_str(), "print(42)");
}
