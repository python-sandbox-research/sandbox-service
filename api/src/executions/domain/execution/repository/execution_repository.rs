use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;

pub trait ExecutionRepository: Send + Sync {
    fn find(
        &self,
        id: ExecutionId,
    ) -> impl Future<Output = Result<Option<Execution>, RepositoryError>> + Send;
    fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
