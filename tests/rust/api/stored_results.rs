use std::sync::Arc;

use crate::support::request::request;
use axum::http::StatusCode;
use python_sandbox::executions::application::use_cases::get_execution::GetExecution;
use python_sandbox::executions::application::use_cases::submit_execution::SubmitExecution;
use python_sandbox::executions::domain::execution::model::code::common::runtime::Runtime;
use python_sandbox::executions::domain::execution::model::code::common::source_code::SourceCode;
use python_sandbox::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use python_sandbox::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use python_sandbox::executions::infrastructure::db::repository::in_memory_execution_repository::InMemoryExecutionRepository;
use python_sandbox::executions::presentation::http::routing::http_state::HttpState;
use python_sandbox::executions::presentation::http::routing::router::router;
use serde_json::{Value, json};

#[tokio::test]
async fn http_returns_stored_execution_states_and_results() {
    let repository = Arc::new(InMemoryExecutionRepository::default());
    let app = router(HttpState {
        submit_execution: SubmitExecution::new(repository.clone()),
        get_execution: GetExecution::new(repository.clone()),
    });
    for exit_code in [0, 7] {
        let mut execution = repository
            .create(
                SourceCode::new("print(42)".into()).unwrap(),
                Runtime::new("python", "3.15").unwrap(),
            )
            .await
            .unwrap();
        let id = execution.id().get();
        let path = format!("/executions/{id}");
        execution.start().unwrap();
        repository.save(execution.clone(), 0).await.unwrap();
        let (status, body) = request(app.clone(), "GET", &path, "").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"id": id, "language": "python", "version": "3.15", "mock": true, "status": "running"})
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
            json!({
                "id": id, "language": "python", "version": "3.15", "mock": true,
                "status": if exit_code == 0 { "succeeded" } else { "failed" },
                "stdout": "stored stdout\n", "stderr": "stored stderr", "exit_code": exit_code,
            })
        );
    }
}
