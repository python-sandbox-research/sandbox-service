use axum::Json;
use axum::extract::{Path, State};

use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::presentation::http::routing::http_state::HttpState;

pub async fn get_execution<R: ExecutionRepository>(
    State(state): State<HttpState<R>>,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<ExecutionView>, ApplicationError> {
    let id = ExecutionId::new(id).ok_or(RepositoryError::NotFound)?;
    Ok(Json(state.get_execution.execute(id).await?))
}
