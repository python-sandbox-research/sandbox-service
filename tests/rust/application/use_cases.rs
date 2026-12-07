use std::sync::Arc;

use python_sandbox::executions::application::application_error::ApplicationError;
use python_sandbox::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use python_sandbox::executions::application::use_cases::get_execution::GetExecution;
use python_sandbox::executions::application::use_cases::submit_execution::SubmitExecution;
use python_sandbox::executions::domain::execution::errors::repository_error::RepositoryError;
use python_sandbox::executions::domain::execution::model::code::common::runtime::Runtime;
use python_sandbox::executions::domain::execution::model::code::common::source_code::SourceCode;
use python_sandbox::executions::domain::execution::model::execution::execution_id::ExecutionId;
use python_sandbox::executions::domain::execution::model::execution::execution_state::ExecutionState;
use python_sandbox::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use python_sandbox::executions::infrastructure::db::repository::in_memory_execution_repository::InMemoryExecutionRepository;

#[tokio::test]
async fn use_cases_register_and_read_from_the_same_repository() {
    let repository = Arc::new(InMemoryExecutionRepository::default());
    let submit = SubmitExecution::new(repository.clone());
    let get = GetExecution::new(repository.clone());
    let id = ExecutionId::new(1).unwrap();
    assert!(matches!(
        get.execute(id).await,
        Err(ApplicationError::Repository(RepositoryError::NotFound))
    ));
    let view = submit
        .execute(SubmitExecutionCommand {
            code: SourceCode::new("print(42)".into()).unwrap(),
            runtime: Runtime::new("python", "3.15").unwrap(),
        })
        .await
        .unwrap();
    assert_eq!(view.id, id.get());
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
}
