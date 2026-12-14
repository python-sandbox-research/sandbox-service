use crate::executions::infrastructure::db::model::relation::Relation;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "execution_outbox")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub execution_id: Uuid,
    pub session_id: String,
    pub step_number: i64,
    pub payload: Json,
}

impl ActiveModelBehavior for ActiveModel {}
