use crate::support::in_memory_execution_repository::InMemoryExecutionRepository;
use std::sync::Arc;

pub fn mock_router() -> axum::Router {
    sandbox_api::bootstrap::router(Arc::new(InMemoryExecutionRepository::default()))
}
