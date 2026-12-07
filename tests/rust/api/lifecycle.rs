use std::time::Duration;

use axum::http::StatusCode;
use python_sandbox::bootstrap::mock_router;
use serde_json::{Value, json};

use crate::support::request::request;

#[tokio::test(start_paused = true)]
async fn submissions_remain_queued_without_an_external_executor() {
    let app = mock_router();
    let versions = ["3.11", "3.12", "3.13", "3.14", "3.15"];
    for (index, version) in versions.iter().enumerate() {
        let input = json!({
            "language": "python", "version": version,
            "code": "raise RuntimeError('this code must never execute')"
        });
        let (status, body) = request(app.clone(), "POST", "/executions", &input.to_string()).await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"id": index + 1, "language": "python", "version": version, "status": "queued", "mock": true})
        );
    }

    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(60)).await;
    tokio::task::yield_now().await;
    for (index, version) in versions.iter().enumerate() {
        let (status, body) = request(
            app.clone(),
            "GET",
            &format!("/executions/{}", index + 1),
            "",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"id": index + 1, "language": "python", "version": version, "status": "queued", "mock": true})
        );
    }
}
