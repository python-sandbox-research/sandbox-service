use crate::executions::application::ports::submission_transaction::SubmissionTransaction;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;

pub trait SubmissionStore: Send + Sync {
    type Transaction: SubmissionTransaction;

    fn begin(&self) -> impl Future<Output = Result<Self::Transaction, RepositoryError>> + Send;
}
