use axum::http::StatusCode;
use python_sandbox::bootstrap::mock_router as router;
use serde_json::json;

use crate::support::request::request;

#[tokio::test]
async fn invalid_requests_are_rejected() {
    let app = router();
    for input in [
        json!({"code": " \n", "language": "python", "version": "3.15"}),
        json!({"code": "print(42)", "language": "python", "version": "3.10"}),
        json!({"code": "console.log(42)", "language": "javascript", "version": "3.15"}),
        json!({"code": "print(42)", "language": "", "version": "3.15"}),
        json!({"code": "print(42)", "language": "python", "version": ""}),
        json!({"code": "print(42)", "language": "python", "version": "22"}),
        json!({"code": "print(42)", "version": "3.15"}),
        json!({"code": "print(42)", "language": "python"}),
        json!({"code": "print(42)", "language": "python", "version": 3.15}),
        json!({"code": "print(42)", "python_version": "3.15"}),
        json!({"language": "python", "version": "3.15"}),
        json!({"code": "print(42)", "language": "python", "version": "3.15", "unknown": true}),
    ] {
        let (status, _) = request(app.clone(), "POST", "/executions", &input.to_string()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{input}");
    }
    let (status, _) = request(app.clone(), "POST", "/executions", "{").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let oversized = json!({"code": "x".repeat(64 * 1024), "language": "python", "version": "3.15"});
    let (status, _) = request(app.clone(), "POST", "/executions", &oversized.to_string()).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    for path in ["/executions/0", "/executions/1"] {
        let (status, _) = request(app.clone(), "GET", path, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    let (status, _) = request(app, "GET", "/executions/not-an-id", "").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
