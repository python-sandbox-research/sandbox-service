use crate::executions::application::application_error::ApplicationError;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::model::execution::execution_state::ExecutionState;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;

pub struct RecordExecutionResult<R> {
    repository: R,
}

impl<R: ExecutionRepository> RecordExecutionResult<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ExecutionId,
        session_id: &str,
        step_number: u64,
        result: ExecutionResult,
    ) -> Result<(), ApplicationError> {
        let mut execution = self
            .repository
            .find(id)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        if execution.session_id().as_str() != session_id
            || execution.step_number().get() != step_number
        {
            return Err(RepositoryError::Conflict.into());
        }
        let revision = execution.revision();
        match execution.state() {
            ExecutionState::Queued => execution.start()?,
            ExecutionState::Running => {}
            ExecutionState::Succeeded(saved) | ExecutionState::Failed(saved) => {
                if saved == &result {
                    return Ok(());
                }
                return Err(RepositoryError::Conflict.into());
            }
        }
        execution.complete(result)?;
        self.repository.save(execution, revision).await?;
        Ok(())
    }
}
