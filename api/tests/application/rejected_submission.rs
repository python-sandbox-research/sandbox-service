use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use std::sync::Arc;

use crate::support::rejecting_repository::RejectingRepository;
use sandbox_api::executions::application::application_error::ApplicationError;
use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::use_cases::submit_execution::SubmitExecution;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::code::common::runtime::Runtime;
use sandbox_api::executions::domain::execution::model::code::common::source_code::SourceCode;

#[tokio::test]
async fn unsuccessful_persistence_is_reported_to_the_caller() {
    let submit = SubmitExecution::new(Arc::new(RejectingRepository));
    let command = SubmitExecutionCommand {
        session_id: SessionId::new("session-1".into()).unwrap(),
        code: SourceCode::new("print(42)".into()).unwrap(),
        runtime: Runtime::new("python", "3.15").unwrap(),
    };
    assert!(matches!(
        submit.execute(command).await,
        Err(ApplicationError::Repository(RepositoryError::Full))
    ));
}
