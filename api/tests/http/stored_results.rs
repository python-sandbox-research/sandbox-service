use crate::support::integration_context::IntegrationContext;
use crate::support::request::request;
use axum::http::StatusCode;
use sandbox_api::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn http_returns_stored_execution_states_and_results() {
    let context = IntegrationContext::new().await;
    let app = context.router();
    for exit_code in [0, 7] {
        let mut execution = context.create("session-1").await;
        let id = execution.id().get();
        let step = execution.step_number().get();
        let path = format!("/executions/{id}");
        execution.start().unwrap();
        context.repository.save(execution.clone(), 0).await.unwrap();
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
        context.repository.save(execution, 1).await.unwrap();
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
    context.finish().await;
}
