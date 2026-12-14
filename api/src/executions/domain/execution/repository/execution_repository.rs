use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::port_future::PortFuture;

pub trait ExecutionRepository: Send + Sync {
    fn find(&self, id: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>>;
    fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> PortFuture<'_, Result<(), RepositoryError>>;
}
