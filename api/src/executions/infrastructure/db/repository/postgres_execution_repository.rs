use crate::executions::application::ports::submission_store::SubmissionStore;
use crate::executions::application::ports::submission_transaction::SubmissionTransaction;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use crate::executions::domain::execution::repository::port_future::PortFuture;
use crate::executions::infrastructure::db::model::execution;
use crate::executions::infrastructure::db::transaction::postgres_submission_transaction::PostgresSubmissionTransaction;
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QuerySelect,
    TransactionTrait,
};

#[derive(Clone)]
pub struct PostgresExecutionRepository {
    db: DatabaseConnection,
}

impl PostgresExecutionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl SubmissionStore for PostgresExecutionRepository {
    fn begin(&self) -> PortFuture<'_, Result<Box<dyn SubmissionTransaction>, RepositoryError>> {
        Box::pin(async move {
            Ok(Box::new(PostgresSubmissionTransaction {
                transaction: self.db.begin().await?,
            }) as Box<dyn SubmissionTransaction>)
        })
    }
}

impl ExecutionRepository for PostgresExecutionRepository {
    fn find(&self, id: ExecutionId) -> PortFuture<'_, Result<Option<Execution>, RepositoryError>> {
        Box::pin(async move {
            let Ok(id) = i64::try_from(id.get()) else {
                return Ok(None);
            };
            execution::Entity::find_by_id(id)
                .one(&self.db)
                .await?
                .map(execution::Model::into_domain)
                .transpose()
        })
    }

    fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> PortFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async move {
            let id = i64::try_from(execution.id().get()).map_err(|_| RepositoryError::NotFound)?;
            let tx = self.db.begin().await?;
            let model = execution::Entity::find_by_id(id)
                .lock_exclusive()
                .one(&tx)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            let current = model.clone().into_domain()?;
            if current.revision() != expected_revision
                || expected_revision.checked_add(1) != Some(execution.revision())
                || current.code() != execution.code()
                || current.runtime() != execution.runtime()
                || current.session_id() != execution.session_id()
                || current.step_number() != execution.step_number()
            {
                return Err(RepositoryError::Conflict);
            }
            model
                .apply_result(&execution)
                .into_active_model()
                .reset_all()
                .update(&tx)
                .await?;
            tx.commit().await?;
            Ok(())
        })
    }
}
