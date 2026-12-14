use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};

use crate::executions::presentation::http::handlers::create_execution::create_execution;
use crate::executions::presentation::http::handlers::get_execution::get_execution;
use crate::executions::presentation::http::routing::http_state::HttpState;

pub fn router(state: HttpState) -> Router {
    Router::new()
        .route("/executions", post(create_execution))
        .route("/executions/{id}", get(get_execution))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state)
}
