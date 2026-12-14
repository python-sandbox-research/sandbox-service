use crate::support::integration_context::IntegrationContext;
use sandbox_api::executions::application::application_error::ApplicationError;
use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::use_cases::get_execution::GetExecution;
use sandbox_api::executions::application::use_cases::submit_execution::SubmitExecution;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::code::common::runtime::Runtime;
use sandbox_api::executions::domain::execution::model::code::common::source_code::SourceCode;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::model::execution::execution_state::ExecutionState;
use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use sandbox_api::executions::infrastructure::db::model::outbox;
use sea_orm::EntityTrait;

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn use_cases_register_and_read_from_the_same_repository() {
    let context = IntegrationContext::new().await;
    let submit = SubmitExecution::new(context.repository.clone());
    let get = GetExecution::new(context.repository.clone());
    let id = ExecutionId::new(uuid::uuid!("39256133-5c27-81fe-a767-3a4dea90b1e6")).unwrap();
    assert!(matches!(
        get.execute(id).await,
        Err(ApplicationError::Repository(RepositoryError::NotFound))
    ));
    let view = submit
        .execute(SubmitExecutionCommand {
            session_id: SessionId::new("session-1".into()).unwrap(),
            code: SourceCode::new("print(42)".into()).unwrap(),
            runtime: Runtime::new("python", "3.15").unwrap(),
        })
        .await
        .unwrap();
    let id = ExecutionId::new(view.id).unwrap();
    assert_eq!(view.language, "python");
    assert_eq!(view.version, "3.15");
    assert_eq!(view.state, ExecutionState::Queued);
    assert_eq!(get.execute(id).await.unwrap().state, ExecutionState::Queued);
    assert_eq!(
        context
            .repository
            .find(id)
            .await
            .unwrap()
            .unwrap()
            .code()
            .as_str(),
        "print(42)"
    );
    let messages = outbox::Entity::find().all(&context.db).await.unwrap();
    assert_eq!(messages.len(), 1);
    let message = &messages[0];
    assert_eq!(message.execution_id, view.id);
    assert_eq!(message.session_id, "session-1");
    assert_eq!(message.step_number, 1);
    assert_eq!(message.payload["code"], "print(42)");
    context.finish().await;
}
