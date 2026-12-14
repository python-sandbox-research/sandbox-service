use crate::support::in_memory_execution_store::InMemoryExecutionStore;
use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::ports::submission_transaction::SubmissionTransaction;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::model::session::step_number::StepNumber;
use sandbox_api::executions::domain::execution::repository::port_future::PortFuture;
use tokio::sync::OwnedMutexGuard;

pub struct InMemorySubmissionTransaction {
    pub store: OwnedMutexGuard<InMemoryExecutionStore>,
    pub execution: Option<Execution>,
    pub message: Option<Execution>,
}

impl SubmissionTransaction for InMemorySubmissionTransaction {
    fn create_execution(
        &mut self,
        command: SubmitExecutionCommand,
    ) -> PortFuture<'_, Result<Execution, RepositoryError>> {
        Box::pin(async move {
            if self.store.executions.len() >= 1024 {
                return Err(RepositoryError::Full);
            }
            // This bounded mock store never removes entries.
            let id = ExecutionId::new(self.store.executions.len() as u64 + 1).unwrap();
            let step = self
                .store
                .executions
                .values()
                .filter(|item| item.session_id() == &command.session_id)
                .count() as u64
                + 1;
            let execution = Execution::queue(
                id,
                command.session_id,
                StepNumber::new(step).unwrap(),
                command.code,
                command.runtime,
            );
            self.execution = Some(execution.clone());
            Ok(execution)
        })
    }

    fn append_outbox<'a>(
        &'a mut self,
        execution: &'a Execution,
    ) -> PortFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move {
            self.message = Some(execution.clone());
            Ok(())
        })
    }

    fn commit(mut self: Box<Self>) -> PortFuture<'static, Result<(), RepositoryError>> {
        Box::pin(async move {
            let execution = self.execution.take().ok_or(RepositoryError::Unavailable)?;
            let message = self.message.take().ok_or(RepositoryError::Unavailable)?;
            self.store.executions.insert(execution.id(), execution);
            self.store.outbox.push(message);
            Ok(())
        })
    }
}
