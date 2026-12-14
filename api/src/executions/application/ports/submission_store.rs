use crate::executions::application::ports::submission_transaction::SubmissionTransaction;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::repository::port_future::PortFuture;

pub trait SubmissionStore: Send + Sync {
    fn begin(&self) -> PortFuture<'_, Result<Box<dyn SubmissionTransaction>, RepositoryError>>;
}
