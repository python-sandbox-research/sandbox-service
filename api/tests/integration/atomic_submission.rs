use crate::support::{integration_context::IntegrationContext, request::request};
use axum::http::StatusCode;
use sandbox_api::bootstrap::router;
use sandbox_api::executions::infrastructure::db::model::{execution, outbox, session_steps};
use sea_orm::{ConnectionTrait, EntityTrait, PaginatorTrait};
use serde_json::{Value, json};
use std::sync::Arc;

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ; run make test"]
async fn submission_commits_execution_step_and_outbox_together() {
    let context = IntegrationContext::new().await;
    let app = router(Arc::new(context.repository.clone()));
    let body = json!({"session_id": "atomic", "code": "print(42)", "language": "python", "version": "3.15"}).to_string();
    context
        .db
        .execute_unprepared(
            "ALTER TABLE execution_outbox ADD CONSTRAINT reject_insert CHECK (false)",
        )
        .await
        .unwrap();
    let (status, _) = request(app.clone(), "POST", "/executions", &body).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        execution::Entity::find().count(&context.db).await.unwrap(),
        0
    );
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 0);
    assert_eq!(
        session_steps::Entity::find()
            .count(&context.db)
            .await
            .unwrap(),
        0
    );
    context
        .db
        .execute_unprepared("ALTER TABLE execution_outbox DROP CONSTRAINT reject_insert")
        .await
        .unwrap();
    let (status, response) = request(app.clone(), "POST", "/executions", &body).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let view: Value = serde_json::from_str(&response).unwrap();
    assert_eq!(
        view["step_number"], 1,
        "rolled back submissions must not leave a gap"
    );
    assert_eq!(view["status"], "queued");
    let message = outbox::Entity::find()
        .one(&context.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(message.payload["execution_id"], view["id"]);
    assert_eq!(message.payload["session_id"], "atomic");
    assert_eq!(message.payload["step_number"], 1);
    assert_eq!(message.payload["schema_version"], 2);
    assert_eq!(message.payload["message_id"], view["id"]);
    assert_eq!(message.execution_id.get_version_num(), 8);
    assert_eq!(message.execution_id.to_string(), view["id"]);
    assert_eq!(message.payload["code"], "print(42)");
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 1);
    let reconnected = context.reconnect().await;
    assert_eq!(
        execution::Entity::find().count(&reconnected).await.unwrap(),
        1
    );
    reconnected.close().await.unwrap();
    let (status, saved) = request(
        app,
        "GET",
        &format!("/executions/{}", view["id"].as_str().unwrap()),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved, response);
    context.finish().await;
}
