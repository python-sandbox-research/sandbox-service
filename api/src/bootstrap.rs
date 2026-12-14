use std::sync::Arc;

use axum::Router;

use crate::executions::application::ports::submission_store::SubmissionStore;
use crate::executions::application::use_cases::get_execution::GetExecution;
use crate::executions::application::use_cases::submit_execution::SubmitExecution;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::presentation::http::routing::http_state::HttpState;
use crate::executions::presentation::http::routing::router::router as http_router;

pub fn router(repository: Arc<impl ExecutionRepository + SubmissionStore + 'static>) -> Router {
    http_router(HttpState {
        submit_execution: SubmitExecution::new(repository.clone()),
        get_execution: GetExecution::new(repository),
    })
}
