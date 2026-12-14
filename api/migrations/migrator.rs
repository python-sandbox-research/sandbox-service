use crate::migrations::initial::Migration;
use sea_orm_migration::prelude::*;

pub struct Migrator;

impl Migrator {
    pub async fn apply(db: &sea_orm::DatabaseConnection) -> Result<(), DbErr> {
        use sea_orm::sea_query::{Alias, Func, Query};
        use sea_orm::{ConnectionTrait, TransactionTrait};
        let tx = db.begin().await?;
        let lock = Query::select()
            .expr(Func::cust(Alias::new("pg_advisory_xact_lock")).arg(76315001))
            .to_owned();
        tx.query_one(&lock).await?;
        Self::up(&tx, None).await?;
        tx.commit().await
    }
}

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(Migration),
            Box::new(crate::migrations::execution_uuid::Migration),
        ]
    }
}
