use python_sandbox::executions::domain::execution::errors::repository_error::RepositoryError;
use python_sandbox::executions::domain::execution::model::code::common::runtime::Runtime;
use python_sandbox::executions::domain::execution::model::code::common::source_code::SourceCode;
use python_sandbox::executions::domain::execution::model::execution::entity::Execution;
use python_sandbox::executions::domain::execution::model::execution::execution_id::ExecutionId;
use python_sandbox::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use python_sandbox::executions::domain::execution::repository::port_future::PortFuture;

pub struct RejectingRepository;

impl ExecutionRepository for RejectingRepository {
    fn create(
        &self,
        _: SourceCode,
        _: Runtime,
    ) -> PortFuture<'_, Result<Execution, RepositoryError>> {
        Box::pin(async { Err(RepositoryError::Full) })
    }
    fn find(&self, _: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>> {
        Box::pin(async { Ok(None) })
    }
    fn save(&self, _: Execution, _: u64) -> PortFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async { Err(RepositoryError::NotFound) })
    }
}
