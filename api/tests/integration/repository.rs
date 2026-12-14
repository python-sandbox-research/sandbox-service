use crate::support::integration_context::IntegrationContext;
use sandbox_api::executions::domain::execution::errors::repository_error::RepositoryError;
use sandbox_api::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use sandbox_api::executions::domain::execution::repository::execution_repository::ExecutionRepository;

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ; run make test"]
async fn postgres_preserves_results_and_rejects_stale_concurrent_writes() {
    let context = IntegrationContext::new().await;
    for exit_code in [0, 7] {
        let queued = context.create("results").await;
        let mut running = queued.clone();
        running.start().unwrap();
        let (a, b) = tokio::join!(
            context.repository.save(running.clone(), 0),
            context.repository.save(running.clone(), 0)
        );
        assert!(matches!(
            (a, b),
            (Ok(()), Err(RepositoryError::Conflict)) | (Err(RepositoryError::Conflict), Ok(()))
        ));
        let mut saved = context.repository.find(queued.id()).await.unwrap().unwrap();
        assert_eq!(saved.state(), running.state());
        assert_eq!(saved.session_id(), queued.session_id());
        assert_eq!(saved.step_number(), queued.step_number());
        saved
            .complete(ExecutionResult {
                stdout: "42\n".into(),
                stderr: "error".into(),
                exit_code,
            })
            .unwrap();
        context.repository.save(saved.clone(), 1).await.unwrap();
        assert_eq!(
            context
                .repository
                .find(saved.id())
                .await
                .unwrap()
                .unwrap()
                .state(),
            saved.state()
        );
        assert_eq!(
            context.repository.save(running, 0).await,
            Err(RepositoryError::Conflict)
        );
    }
    context.finish().await;
}
