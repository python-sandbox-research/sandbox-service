use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::application::ports::submission_store::SubmissionStore;
use crate::executions::application::ports::submission_transaction::SubmissionTransaction;

#[derive(Clone)]
pub struct SubmitExecution<R> {
    submissions: R,
}

impl<R: SubmissionStore> SubmitExecution<R> {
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

    pub fn new(submissions: R) -> Self {
        Self { submissions }
    }
}
