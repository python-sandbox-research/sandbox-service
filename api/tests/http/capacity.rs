use crate::support::mock_router::mock_router as router;
use axum::http::StatusCode;

use crate::support::request::request;

#[tokio::test(start_paused = true)]
async fn mock_storage_is_bounded() {
    let app = router();
    let input =
        r#"{"session_id":"session-1","code":"print(42)","language": "python", "version":"3.15"}"#;
    let (status, body) = request(app.clone(), "POST", "/executions", input).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let first: serde_json::Value = serde_json::from_str(&body).unwrap();
    let path = format!("/executions/{}", first["id"].as_str().unwrap());
    for _ in 1..1024 {
        let (status, _) = request(app.clone(), "POST", "/executions", input).await;
        assert_eq!(status, StatusCode::ACCEPTED);
    }
    let (status, _) = request(app.clone(), "POST", "/executions", input).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let (status, _) = request(app, "GET", &path, "").await;
    assert_eq!(status, StatusCode::OK);
}
