use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;

pub trait SubmissionTransaction: Send {
    fn create_execution(
        &mut self,
        command: SubmitExecutionCommand,
    ) -> impl Future<Output = Result<Execution, RepositoryError>> + Send;

    fn append_outbox(
        &mut self,
        execution: &Execution,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn commit(self) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
