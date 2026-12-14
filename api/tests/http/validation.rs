use crate::support::integration_context::IntegrationContext;
use crate::support::request::request;
use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn invalid_requests_are_rejected() {
    let context = IntegrationContext::new().await;
    let app = context.router();
    for input in [
        json!({"code": "print(42)", "language": "python", "version": "3.15"}),
        json!({"session_id": "", "code": "print(42)", "language": "python", "version": "3.15"}),
        json!({"session_id": "bad/session", "code": "print(42)", "language": "python", "version": "3.15"}),
        json!({"session_id": "x".repeat(129), "code": "print(42)", "language": "python", "version": "3.15"}),
        json!({"session_id": "session-1", "code": " \n", "language": "python", "version": "3.15"}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "python", "version": "3.10"}),
        json!({"session_id": "session-1", "code": "console.log(42)", "language": "javascript", "version": "3.15"}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "", "version": "3.15"}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "python", "version": ""}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "python", "version": "22"}),
        json!({"session_id": "session-1", "code": "print(42)", "version": "3.15"}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "python"}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "python", "version": 3.15}),
        json!({"session_id": "session-1", "code": "print(42)", "python_version": "3.15"}),
        json!({"session_id": "session-1", "language": "python", "version": "3.15"}),
        json!({"session_id": "session-1", "code": "print(42)", "language": "python", "version": "3.15", "unknown": true}),
    ] {
        let (status, _) = request(app.clone(), "POST", "/executions", &input.to_string()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{input}");
    }
    let (status, _) = request(app.clone(), "POST", "/executions", "{").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let oversized = json!({"session_id": "session-1", "code": "x".repeat(64 * 1024), "language": "python", "version": "3.15"});
    let (status, _) = request(app.clone(), "POST", "/executions", &oversized.to_string()).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    for path in [
        "/executions/39256133-5c27-81fe-a767-3a4dea90b1e6",
        "/executions/39256133-5c27-41fe-a767-3a4dea90b1e6",
    ] {
        let (status, _) = request(app.clone(), "GET", path, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    for path in ["/executions/0", "/executions/1", "/executions/not-an-id"] {
        let (status, _) = request(app.clone(), "GET", path, "").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    context.finish().await;
}
