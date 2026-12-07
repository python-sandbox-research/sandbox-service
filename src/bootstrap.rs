use std::sync::Arc;

use axum::Router;

use crate::executions::application::use_cases::get_execution::GetExecution;
use crate::executions::application::use_cases::submit_execution::SubmitExecution;
use crate::executions::infrastructure::db::repository::in_memory_execution_repository::InMemoryExecutionRepository;
use crate::executions::presentation::http::routing::http_state::HttpState;
use crate::executions::presentation::http::routing::router::router;

pub fn mock_router() -> Router {
    let repository = Arc::new(InMemoryExecutionRepository::default());
    router(HttpState {
        submit_execution: SubmitExecution::new(repository.clone()),
        get_execution: GetExecution::new(repository),
    })
}
