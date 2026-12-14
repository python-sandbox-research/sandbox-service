use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::ports::submission_store::SubmissionStore;
use sandbox_api::executions::application::use_cases::submit_execution::SubmitExecution;
use sandbox_api::executions::domain::execution::model::code::common::{
    runtime::Runtime, source_code::SourceCode,
};
use sandbox_api::executions::domain::execution::model::execution::{
    entity::Execution, execution_id::ExecutionId,
};
use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use std::sync::Arc;

pub async fn submit(
    repository: Arc<impl ExecutionRepository + SubmissionStore + 'static>,
    session: &str,
    code: &str,
) -> Execution {
    let view = SubmitExecution::new(repository.clone())
        .execute(SubmitExecutionCommand {
            session_id: SessionId::new(session.into()).unwrap(),
            code: SourceCode::new(code.into()).unwrap(),
            runtime: Runtime::new("python", "3.15").unwrap(),
        })
        .await
        .unwrap();
    repository
        .find(ExecutionId::new(view.id).unwrap())
        .await
        .unwrap()
        .unwrap()
}
