use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::presentation::http::dto::execution_request::ExecutionRequest;
use crate::executions::presentation::http::routing::http_state::HttpState;

pub async fn create_execution(
    State(state): State<HttpState>,
    Json(request): Json<ExecutionRequest>,
) -> Result<(StatusCode, Json<ExecutionView>), ApplicationError> {
    let command = request.try_into().map_err(ApplicationError::from)?;
    let view = state.submit_execution.execute(command).await?;
    Ok((StatusCode::ACCEPTED, Json(view)))
}
