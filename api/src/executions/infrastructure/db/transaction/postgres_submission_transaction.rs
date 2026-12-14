use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::application::ports::submission_transaction::SubmissionTransaction;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::repository::port_future::PortFuture;
use crate::executions::infrastructure::db::model::{execution, outbox, session_steps};
use crate::executions::infrastructure::db::new_execution_id::new_execution_id;
use crate::executions::infrastructure::messaging::dto::run_execution::RunExecution;
use sea_orm::sea_query::{Expr, ExprTrait, OnConflict};
use sea_orm::{ActiveModelTrait, DatabaseTransaction, EntityTrait, Set};

pub struct PostgresSubmissionTransaction {
    pub transaction: DatabaseTransaction,
}

impl SubmissionTransaction for PostgresSubmissionTransaction {
    fn create_execution(
        &mut self,
        command: SubmitExecutionCommand,
    ) -> PortFuture<'_, Result<Execution, RepositoryError>> {
        Box::pin(async move {
            // Hold the session lock until the execution and its outbox message are committed.
            let session = session_steps::Entity::insert(session_steps::ActiveModel {
                session_id: Set(command.session_id.as_str().to_owned()),
                last_step: Set(1),
            })
            .on_conflict(
                OnConflict::column(session_steps::Column::SessionId)
                    .value(
                        session_steps::Column::LastStep,
                        Expr::col((session_steps::Entity, session_steps::Column::LastStep)).add(1),
                    )
                    .to_owned(),
            )
            .exec_with_returning(&self.transaction)
            .await?;
            execution::ActiveModel {
                id: Set(new_execution_id()?),
                session_id: Set(command.session_id.as_str().to_owned()),
                step_number: Set(session.last_step),
                code: Set(command.code.as_str().to_owned()),
                language: Set(command.runtime.language().into()),
                version: Set(command.runtime.version().into()),
                status: Set("queued".into()),
                stdout: Set(None),
                stderr: Set(None),
                exit_code: Set(None),
                revision: Set(0),
            }
            .insert(&self.transaction)
            .await?
            .into_domain()
        })
    }

    fn append_outbox<'a>(
        &'a mut self,
        execution: &'a Execution,
    ) -> PortFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move {
            let payload = serde_json::to_value(RunExecution::from(execution))
                .map_err(|_| RepositoryError::Unavailable)?;
            outbox::ActiveModel {
                execution_id: Set(execution.id().get()),
                session_id: Set(execution.session_id().as_str().to_owned()),
                step_number: Set(i64::try_from(execution.step_number().get())
                    .map_err(|_| RepositoryError::Unavailable)?),
                payload: Set(payload),
            }
            .insert(&self.transaction)
            .await?;
            Ok(())
        })
    }

    fn commit(self: Box<Self>) -> PortFuture<'static, Result<(), RepositoryError>> {
        Box::pin(async move { Ok(self.transaction.commit().await?) })
    }
}
