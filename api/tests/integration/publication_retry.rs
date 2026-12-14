use crate::support::integration_context::IntegrationContext;
use crate::support::rabbit_queue::RabbitQueue;
use lapin::options::QueueDeleteOptions;
use sandbox_api::executions::infrastructure::db::model::outbox;
use sea_orm::{ConnectionTrait, EntityTrait, PaginatorTrait};
use std::time::Duration;
use tokio::time::timeout;

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ; run make test"]
async fn unrouted_and_confirmed_but_uncommitted_messages_retry_before_next_step() {
    let context = IntegrationContext::new().await;
    let queue = RabbitQueue::new(&context).await;
    let first = context.create("retry").await;
    let second = context.create("retry").await;
    let poller = queue.poller(&context.db).await;
    queue
        .channel
        .queue_delete(queue.name.clone().into(), QueueDeleteOptions::default())
        .await
        .unwrap();
    assert!(
        timeout(Duration::from_secs(15), poller.run())
            .await
            .expect("poller must return control to bootstrap on failure")
            .is_err(),
        "broker return must not count as successful delivery"
    );
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 2);
    drop(poller);
    let poller = queue.poller(&context.db).await;
    context.db.execute_unprepared(
        "CREATE FUNCTION reject_delete() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected delete failure'; END $$; \
         CREATE TRIGGER reject_delete BEFORE DELETE ON execution_outbox FOR EACH ROW EXECUTE FUNCTION reject_delete();"
    ).await.unwrap();
    assert!(poller.publish_next().await.is_err());
    let delivered = queue.receive().await;
    assert_eq!(delivered["execution_id"], first.id().get().to_string());
    assert_eq!(outbox::Entity::find().count(&context.db).await.unwrap(), 2);
    context
        .db
        .execute_unprepared("DROP TRIGGER reject_delete ON execution_outbox")
        .await
        .unwrap();
    assert_eq!(poller.publish_next().await.unwrap(), Some(first.id().get()));
    let redelivered = queue.receive().await;
    assert_eq!(
        delivered, redelivered,
        "retry must retain message ID and step"
    );
    assert_eq!(
        poller.publish_next().await.unwrap(),
        Some(second.id().get())
    );
    assert_eq!(queue.receive().await["step_number"], 2);
    assert_eq!(poller.publish_next().await.unwrap(), None);
    drop(poller);
    queue.finish().await;
    context.finish().await;
}
