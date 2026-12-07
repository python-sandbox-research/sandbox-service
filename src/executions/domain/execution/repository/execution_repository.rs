use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::port_future::PortFuture;

pub trait ExecutionRepository: Send + Sync {
    fn create(
        &self,
        code: SourceCode,
        runtime: Runtime,
    ) -> PortFuture<'_, Result<Execution, RepositoryError>>;
    fn find(&self, id: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>>;
    fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> PortFuture<'_, Result<(), RepositoryError>>;
}
