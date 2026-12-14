use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use sandbox_api::executions::domain::execution::repository::port_future::PortFuture;

pub struct RejectingRepository;

impl SubmissionStore for RejectingRepository {
    fn begin(&self) -> PortFuture<'_, Result<Box<dyn SubmissionTransaction>, RepositoryError>> {
        Box::pin(async { Err(RepositoryError::Full) })
    }
}

impl ExecutionRepository for RejectingRepository {
    fn find(&self, _: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>> {
        Box::pin(async { Ok(None) })
    }
    fn save(&self, _: Execution, _: u64) -> PortFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async { Err(RepositoryError::NotFound) })
    }
}
use sandbox_api::executions::application::ports::submission_store::SubmissionStore;
use sandbox_api::executions::application::ports::submission_transaction::SubmissionTransaction;
