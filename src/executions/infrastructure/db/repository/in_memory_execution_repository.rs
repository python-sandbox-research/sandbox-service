use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::domain::execution::repository::port_future::PortFuture;
use std::collections::HashMap;
use tokio::sync::Mutex;

// shortcut: jobs are lost on restart; use durable storage before real execution.
#[derive(Default)]
pub struct InMemoryExecutionRepository {
    executions: Mutex<HashMap<ExecutionId, Execution>>,
}

impl ExecutionRepository for InMemoryExecutionRepository {
    fn create(
        &self,
        code: SourceCode,
        runtime: Runtime,
    ) -> PortFuture<'_, Result<Execution, RepositoryError>> {
        Box::pin(async move {
            let mut executions = self.executions.lock().await;
            if executions.len() >= 1024 {
                return Err(RepositoryError::Full);
            }
            // This bounded mock store never removes entries.
            let id = ExecutionId::new(executions.len() as u64 + 1).unwrap();
            let execution = Execution::queue(id, code, runtime);
            executions.insert(id, execution.clone());
            Ok(execution)
        })
    }

    fn find(&self, id: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>> {
        Box::pin(async move { Ok(self.executions.lock().await.get(&id).cloned()) })
    }

    fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> PortFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async move {
            let mut executions = self.executions.lock().await;
            let current = executions
                .get_mut(&execution.id())
                .ok_or(RepositoryError::NotFound)?;
            if current.revision() != expected_revision
                || expected_revision.checked_add(1) != Some(execution.revision())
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
