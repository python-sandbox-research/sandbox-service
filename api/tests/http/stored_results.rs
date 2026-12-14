use std::sync::Arc;

use crate::support::in_memory_execution_repository::InMemoryExecutionRepository;
use crate::support::request::request;
use crate::support::submit::submit;
use axum::http::StatusCode;
use sandbox_api::executions::application::use_cases::get_execution::GetExecution;
use sandbox_api::executions::application::use_cases::submit_execution::SubmitExecution;
use sandbox_api::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use sandbox_api::executions::presentation::http::routing::http_state::HttpState;
use sandbox_api::executions::presentation::http::routing::router::router;
use serde_json::{Value, json};

#[tokio::test]
async fn http_returns_stored_execution_states_and_results() {
    let repository = Arc::new(InMemoryExecutionRepository::default());
    let app = router(HttpState {
        submit_execution: SubmitExecution::new(repository.clone()),
        get_execution: GetExecution::new(repository.clone()),
    });
    for exit_code in [0, 7] {
        let mut execution = submit(repository.clone(), "session-1", "print(42)").await;
        let id = execution.id().get();
        let step = execution.step_number().get();
        let path = format!("/executions/{id}");
        execution.start().unwrap();
        repository.save(execution.clone(), 0).await.unwrap();
        let (status, body) = request(app.clone(), "GET", &path, "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"session_id": "session-1", "id": id, "step_number": step, "language": "python", "version": "3.15", "status": "running"})
        );
        execution
            .complete(ExecutionResult {
                stdout: "stored stdout\n".into(),
                stderr: "stored stderr".into(),
                exit_code,
            })
            .unwrap();
        repository.save(execution, 1).await.unwrap();
        let (status, body) = request(app.clone(), "GET", &path, "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"session_id": "session-1",
                "id": id, "step_number": step, "language": "python", "version": "3.15",
                "status": if exit_code == 0 { "succeeded" } else { "failed" },
                "stdout": "stored stdout\n", "stderr": "stored stderr", "exit_code": exit_code,
            })
        );
    }
}
