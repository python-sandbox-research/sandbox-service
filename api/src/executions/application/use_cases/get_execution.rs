use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use std::sync::Arc;

#[derive(Clone)]
pub struct GetExecution {
    repository: Arc<dyn ExecutionRepository>,
}

impl GetExecution {
    pub async fn execute(&self, id: ExecutionId) -> Result<ExecutionView, ApplicationError> {
        let execution = self
            .repository
            .find(id)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        Ok(ExecutionView::from_execution(&execution))
    }

    pub fn new(repository: Arc<dyn ExecutionRepository>) -> Self {
        Self { repository }
    }
}
