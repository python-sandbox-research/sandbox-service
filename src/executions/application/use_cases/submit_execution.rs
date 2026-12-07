use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use std::sync::Arc;

#[derive(Clone)]
pub struct SubmitExecution {
    repository: Arc<dyn ExecutionRepository>,
}

impl SubmitExecution {
    pub async fn execute(
        &self,
        command: SubmitExecutionCommand,
    ) -> Result<ExecutionView, ApplicationError> {
        let execution = self
            .repository
            .create(command.code, command.runtime)
            .await?;
        Ok(ExecutionView::from_execution(&execution))
    }

    pub fn new(repository: Arc<dyn ExecutionRepository>) -> Self {
        Self { repository }
    }
}
