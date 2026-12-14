use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;

#[derive(Clone)]
pub struct GetExecution<R> {
    repository: R,
}

impl<R: ExecutionRepository> GetExecution<R> {
    pub async fn execute(&self, id: ExecutionId) -> Result<ExecutionView, ApplicationError> {
        let execution = self
            .repository
            .find(id)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        Ok(ExecutionView::from_execution(&execution))
    }

    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}
