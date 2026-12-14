use crate::executions::application::ports::submission_store::SubmissionStore;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::model::execution::execution_state::ExecutionState;
use crate::executions::domain::execution::repository::execution_repository::ExecutionRepository;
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
    type Transaction = PostgresSubmissionTransaction;

    async fn begin(&self) -> Result<Self::Transaction, RepositoryError> {
        Ok(PostgresSubmissionTransaction {
            transaction: self.db.begin().await?,
        })
    }
}

impl ExecutionRepository for PostgresExecutionRepository {
    async fn find(&self, id: ExecutionId) -> Result<Option<Execution>, RepositoryError> {
        execution::Entity::find_by_id(id.get())
            .one(&self.db)
            .await?
            .map(execution::Model::into_domain)
            .transpose()
    }

    async fn save(
        &self,
        execution: Execution,
        expected_revision: u64,
    ) -> Result<(), RepositoryError> {
        let id = execution.id().get();
        let tx = self.db.begin().await?;
        let model = execution::Entity::find_by_id(id)
            .lock_exclusive()
            .one(&tx)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        let current = model.clone().into_domain()?;
        // A result can arrive before any running event. Persist both transitions atomically.
        let completed_from_queue = matches!(current.state(), ExecutionState::Queued)
            && matches!(
                execution.state(),
                ExecutionState::Succeeded(_) | ExecutionState::Failed(_)
            )
            && expected_revision.checked_add(2) == Some(execution.revision());
        if current.revision() != expected_revision
            || (!completed_from_queue
                && expected_revision.checked_add(1) != Some(execution.revision()))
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
    }
}
