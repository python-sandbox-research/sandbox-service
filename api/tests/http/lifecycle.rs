use std::time::Duration;

use crate::support::mock_router::mock_router;
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::support::request::request;

#[tokio::test(start_paused = true)]
async fn submissions_remain_queued_without_an_external_executor() {
    let app = mock_router();
    let mut ids = Vec::new();
    let versions = ["3.11", "3.12", "3.13", "3.14", "3.15"];
    for (index, version) in versions.iter().enumerate() {
        let input = json!({"session_id": "session-1",
            "language": "python", "version": version,
            "code": "raise RuntimeError('this code must never execute')"
        });
        let (status, body) = request(app.clone(), "POST", "/executions", &input.to_string()).await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let response: Value = serde_json::from_str(&body).unwrap();
        let id = uuid::Uuid::parse_str(response["id"].as_str().unwrap()).unwrap();
        assert_eq!(id.get_version_num(), 8);
        assert_eq!(id.get_variant(), uuid::Variant::RFC4122);
        assert!(!ids.contains(&id));
        ids.push(id);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"session_id": "session-1", "id": ids[index], "step_number": index + 1, "language": "python", "version": version, "status": "queued"})
        );
    }

    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(60)).await;
    tokio::task::yield_now().await;
    for (index, version) in versions.iter().enumerate() {
        let (status, body) = request(
            app.clone(),
            "GET",
            &format!("/executions/{}", ids[index]),
            "",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"session_id": "session-1", "id": ids[index], "step_number": index + 1, "language": "python", "version": version, "status": "queued"})
        );
    }
}
