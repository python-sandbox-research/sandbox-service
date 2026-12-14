use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::repository::port_future::PortFuture;

/// Stages both writes on one transaction; dropping it without commit rolls them back.
pub trait SubmissionTransaction: Send {
    fn create_execution(
        &mut self,
        command: SubmitExecutionCommand,
    ) -> PortFuture<'_, Result<Execution, RepositoryError>>;

    fn append_outbox<'a>(
        &'a mut self,
        execution: &'a Execution,
    ) -> PortFuture<'a, Result<(), RepositoryError>>;

    fn commit(self: Box<Self>) -> PortFuture<'static, Result<(), RepositoryError>>;
}
