use crate::support::integration_context::IntegrationContext;
use sandbox_api::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use sandbox_api::executions::application::ports::submission_store::SubmissionStore;
use sandbox_api::executions::application::ports::submission_transaction::SubmissionTransaction;
use sandbox_api::executions::domain::execution::model::code::common::{
    runtime::Runtime, source_code::SourceCode,
};
use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use sandbox_api::executions::infrastructure::db::model::{execution, outbox};
use sea_orm::{EntityTrait, PaginatorTrait};

#[tokio::test]
#[ignore = "requires PostgreSQL; run make test"]
async fn abandoning_submission_discards_both_writes_and_releases_the_session_step() {
    let context = IntegrationContext::new().await;
    let mut transaction = context.repository.begin().await.unwrap();
    let execution = transaction
        .create_execution(SubmitExecutionCommand {
            session_id: SessionId::new("abandoned".into()).unwrap(),
            code: SourceCode::new("print(42)".into()).unwrap(),
            runtime: Runtime::new("python", "3.15").unwrap(),
        })
        .await
        .unwrap();
    transaction.append_outbox(&execution).await.unwrap();
    assert_eq!(
        execution::Entity::find().count(&context.db).await.unwrap(),
        0
    );
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 0);
    drop(transaction);

    let saved = context.create("abandoned").await;
    assert_eq!(saved.step_number().get(), 1);
    assert_eq!(
        execution::Entity::find().count(&context.db).await.unwrap(),
        1
    );
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 1);
    context.finish().await;
}
