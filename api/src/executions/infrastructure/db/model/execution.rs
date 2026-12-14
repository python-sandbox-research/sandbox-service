use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::model::execution::execution_state::ExecutionState;
use crate::executions::domain::execution::model::session::session_id::SessionId;
use crate::executions::domain::execution::model::session::step_number::StepNumber;
use crate::executions::infrastructure::db::model::relation::Relation;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "executions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub session_id: String,
    pub step_number: i64,
    pub code: String,
    pub language: String,
    pub version: String,
    pub status: String,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub exit_code: Option<i32>,
    pub revision: i64,
}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    pub fn into_domain(self) -> Result<Execution, RepositoryError> {
        let invalid = || RepositoryError::Unavailable;
        let id =
            ExecutionId::new(u64::try_from(self.id).map_err(|_| invalid())?).ok_or_else(invalid)?;
        let step = StepNumber::new(u64::try_from(self.step_number).map_err(|_| invalid())?)
            .ok_or_else(invalid)?;
        let session = SessionId::new(self.session_id).map_err(|_| invalid())?;
        let code = SourceCode::new(self.code).map_err(|_| invalid())?;
        let runtime = Runtime::new(&self.language, &self.version).map_err(|_| invalid())?;
        let mut execution = Execution::queue(id, session, step, code, runtime);
        match (
            self.status.as_str(),
            self.stdout,
            self.stderr,
            self.exit_code,
        ) {
            ("queued", None, None, None) => {}
            ("running", None, None, None) => execution.start().map_err(|_| invalid())?,
            (status @ ("succeeded" | "failed"), Some(stdout), Some(stderr), Some(exit_code))
                if (status == "succeeded") == (exit_code == 0) =>
            {
                execution.start().map_err(|_| invalid())?;
                execution
                    .complete(ExecutionResult {
                        stdout,
                        stderr,
                        exit_code,
                    })
                    .map_err(|_| invalid())?;
            }
            _ => return Err(invalid()),
        }
        if u64::try_from(self.revision).ok() != Some(execution.revision()) {
            return Err(invalid());
        }
        Ok(execution)
    }

    pub fn apply_result(mut self, execution: &Execution) -> Self {
        let (status, result) = match execution.state() {
            ExecutionState::Queued => ("queued", None),
            ExecutionState::Running => ("running", None),
            ExecutionState::Succeeded(result) => ("succeeded", Some(result)),
            ExecutionState::Failed(result) => ("failed", Some(result)),
        };
        self.status = status.into();
        self.revision = execution.revision() as i64;
        self.stdout = result.map(|r| r.stdout.clone());
        self.stderr = result.map(|r| r.stderr.clone());
        self.exit_code = result.map(|r| r.exit_code);
        self
    }
}
