use crate::support::integration_context::IntegrationContext;
use crate::support::submit::submit;
use std::sync::Arc;
use tokio::task::JoinSet;

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ; run make test"]
async fn concurrent_submissions_allocate_contiguous_steps_per_session() {
    let context = IntegrationContext::new().await;
    let mut tasks = JoinSet::new();
    for _ in 0..20 {
        let repository = context.repository.clone();
        tasks.spawn(async move {
            submit(Arc::new(repository), "same-session", "print(42)")
                .await
                .step_number()
                .get()
        });
    }
    let mut steps = Vec::new();
    while let Some(step) = tasks.join_next().await {
        steps.push(step.unwrap());
    }
    steps.sort_unstable();
    assert_eq!(steps, (1..=20).collect::<Vec<_>>());
    assert_eq!(context.create("other-session").await.step_number().get(), 1);
    context.finish().await;
}
