use crate::error::Error;
use crate::executions::infrastructure::db::model::outbox;
use crate::executions::infrastructure::messaging::rabbitmq::publisher::RabbitPublisher;
use sea_orm::sea_query::{Alias, Expr, ExprTrait, LockBehavior, LockType, Query};
use sea_orm::{
    DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect, TransactionTrait,
};
use std::time::Duration;
use tokio::time::sleep;

pub struct OutboxPoller {
    db: DatabaseConnection,
    publisher: RabbitPublisher,
}

impl OutboxPoller {
    pub fn new(db: DatabaseConnection, publisher: RabbitPublisher) -> Self {
        Self { db, publisher }
    }

    pub async fn publish_next(&self) -> Result<Option<uuid::Uuid>, Error> {
        let tx = self.db.begin().await?;
        // A locked predecessor remains visible: SKIP LOCKED must not let its next step overtake it.
        let earlier = Alias::new("earlier");
        let predecessor = Query::select()
            .expr(Expr::val(1))
            .from_as(outbox::Entity, earlier.clone())
            .and_where(
                Expr::col((earlier.clone(), outbox::Column::SessionId))
                    .equals((outbox::Entity, outbox::Column::SessionId)),
            )
            .and_where(
                Expr::col((earlier, outbox::Column::StepNumber))
                    .lt(Expr::col((outbox::Entity, outbox::Column::StepNumber))),
            )
            .to_owned();
        let mut query = outbox::Entity::find()
            .filter(Expr::exists(predecessor).not())
            .order_by_asc(outbox::Column::ExecutionId);
        QuerySelect::query(&mut query).lock_with_tables_behavior(
            LockType::Update,
            [outbox::Entity],
            LockBehavior::SkipLocked,
        );
        let message = query.one(&tx).await?;
        let Some(message) = message else {
            tx.rollback().await?;
            return Ok(None);
        };
        if let Err(error) = self.publisher.publish(&message).await {
            tx.rollback().await?;
            return Err(error);
        }
        outbox::Entity::delete_by_id(message.execution_id)
            .exec(&tx)
            .await?;
        tx.commit().await?;
        Ok(Some(message.execution_id))
    }

    pub async fn run(db: DatabaseConnection, url: &str, queue: &str) {
        loop {
            match RabbitPublisher::connect(url, queue).await {
                Ok(publisher) => {
                    let poller = Self::new(db.clone(), publisher);
                    loop {
                        match poller.publish_next().await {
                            Ok(Some(id)) => println!("Published execution {id}"),
                            Ok(None) => sleep(Duration::from_millis(200)).await,
                            Err(error) => {
                                eprintln!("Outbox publish failed; will retry: {error}");
                                break;
                            }
                        }
                    }
                }
                Err(error) => eprintln!("RabbitMQ connection failed; will retry: {error}"),
            }
            sleep(Duration::from_secs(1)).await;
        }
    }
}
