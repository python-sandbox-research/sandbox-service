use crate::support::integration_context::IntegrationContext;
use sandbox_api::executions::application::application_error::ApplicationError;
use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::use_cases::submit_execution::SubmitExecution;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::code::common::runtime::Runtime;
use sandbox_api::executions::domain::execution::model::code::common::source_code::SourceCode;
use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use sandbox_api::executions::infrastructure::db::repository::postgres_execution_repository::PostgresExecutionRepository;

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn unsuccessful_persistence_is_reported_to_the_caller() {
    let context = IntegrationContext::new().await;
    let db = context.reconnect().await;
    let submit = SubmitExecution::new(PostgresExecutionRepository::new(db.clone()));
    db.close().await.unwrap();
    let command = SubmitExecutionCommand {
        session_id: SessionId::new("session-1".into()).unwrap(),
        code: SourceCode::new("print(42)".into()).unwrap(),
        runtime: Runtime::new("python", "3.15").unwrap(),
    };
    assert!(matches!(
        submit.execute(command).await,
        Err(ApplicationError::Repository(RepositoryError::Unavailable))
    ));
    context.finish().await;
}
