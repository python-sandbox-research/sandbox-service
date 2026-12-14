use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};

use crate::executions::application::ports::submission_store::SubmissionStore;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::presentation::http::handlers::create_execution::create_execution;
use crate::executions::presentation::http::handlers::get_execution::get_execution;
use crate::executions::presentation::http::routing::http_state::HttpState;

pub fn router<R>(state: HttpState<R>) -> Router
where
    R: ExecutionRepository + SubmissionStore + Clone + 'static,
{
    Router::new()
        .route("/executions", post(create_execution::<R>))
        .route("/executions/{id}", get(get_execution::<R>))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state)
}
