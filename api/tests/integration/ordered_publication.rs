use crate::support::integration_context::IntegrationContext;
use crate::support::rabbit_queue::RabbitQueue;
use sandbox_api::executions::infrastructure::db::model::outbox;
use sea_orm::{EntityTrait, PaginatorTrait, QuerySelect, TransactionTrait};

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ; run make test"]
async fn locked_predecessor_blocks_its_session_but_not_other_sessions() {
    let context = IntegrationContext::new().await;
    let queue = RabbitQueue::new(&context).await;
    let first = context.create("session-a").await;
    let second = context.create("session-a").await;
    let independent = context.create("session-b").await;
    let poller = queue.poller(&context.db).await;
    let another_poller = queue.poller(&context.db).await;
    let lock = context.db.begin().await.unwrap();
    outbox::Entity::find_by_id(first.id().get())
        .lock_exclusive()
        .one(&lock)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        poller.publish_next().await.unwrap(),
        Some(independent.id().get())
    );
    assert_eq!(another_poller.publish_next().await.unwrap(), None);
    assert_eq!(queue.receive().await["session_id"], "session-b");
    lock.rollback().await.unwrap();
    let (a, b) = tokio::join!(poller.publish_next(), another_poller.publish_next());
    a.unwrap();
    b.unwrap();
    while poller.publish_next().await.unwrap().is_some() {}
    let a = queue.receive().await;
    let b = queue.receive().await;
    assert_eq!(a["execution_id"], first.id().get().to_string());
    assert_eq!(a["step_number"], 1);
    assert_eq!(b["execution_id"], second.id().get().to_string());
    assert_eq!(b["step_number"], 2);
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 0);
    drop((poller, another_poller));
    queue.finish().await;
    context.finish().await;
}
