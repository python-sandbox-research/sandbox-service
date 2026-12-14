use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::application::ports::submission_store::SubmissionStore;
use std::sync::Arc;

#[derive(Clone)]
pub struct SubmitExecution {
    submissions: Arc<dyn SubmissionStore>,
}

impl SubmitExecution {
    pub async fn execute(
        &self,
        command: SubmitExecutionCommand,
    ) -> Result<ExecutionView, ApplicationError> {
        let mut transaction = self.submissions.begin().await?;
        let execution = transaction.create_execution(command).await?;
        transaction.append_outbox(&execution).await?;
        transaction.commit().await?;
        Ok(ExecutionView::from_execution(&execution))
    }

    pub fn new(submissions: Arc<dyn SubmissionStore>) -> Self {
        Self { submissions }
    }
}
