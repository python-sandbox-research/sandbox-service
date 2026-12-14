use crate::support::in_memory_execution_store::InMemoryExecutionStore;
use crate::support::in_memory_submission_transaction::InMemorySubmissionTransaction;
use sandbox_api::executions::application::ports::submission_store::SubmissionStore;
use sandbox_api::executions::application::ports::submission_transaction::SubmissionTransaction;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use sandbox_api::executions::domain::execution::repository::port_future::PortFuture;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Default)]
pub struct InMemoryExecutionRepository {
    store: Arc<Mutex<InMemoryExecutionStore>>,
}

impl InMemoryExecutionRepository {
    pub async fn outbox(&self) -> Vec<Execution> {
        self.store.lock().await.outbox.clone()
    }
}

impl SubmissionStore for InMemoryExecutionRepository {
    fn begin(&self) -> PortFuture<'_, Result<Box<dyn SubmissionTransaction>, RepositoryError>> {
        Box::pin(async move {
            Ok(Box::new(InMemorySubmissionTransaction {
                store: self.store.clone().lock_owned().await,
                execution: None,
                message: None,
            }) as Box<dyn SubmissionTransaction>)
        })
    }
}

impl ExecutionRepository for InMemoryExecutionRepository {
    fn find(&self, id: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>> {
        Box::pin(async move { Ok(self.store.lock().await.executions.get(&id).cloned()) })
    }

    fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> PortFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async move {
            let mut store = self.store.lock().await;
            let current = store
                .executions
                .get_mut(&execution.id())
                .ok_or(RepositoryError::NotFound)?;
            if current.revision() != expected_revision
                || expected_revision.checked_add(1) != Some(execution.revision())
                || current.session_id() != execution.session_id()
                || current.step_number() != execution.step_number()
                || current.code() != execution.code()
                || current.runtime() != execution.runtime()
            {
                return Err(RepositoryError::Conflict);
            }
            *current = execution;
            Ok(())
        })
    }
}
