use crate::executions::domain::execution::errors::domain_error::DomainError;
use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use crate::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::model::execution::execution_state::ExecutionState;
use crate::executions::domain::execution::model::session::session_id::SessionId;
use crate::executions::domain::execution::model::session::step_number::StepNumber;

#[derive(Clone, Debug)]
pub struct Execution {
    id: ExecutionId,
    session_id: SessionId,
    step_number: StepNumber,
    code: SourceCode,
    runtime: Runtime,
    state: ExecutionState,
    revision: u64,
}

impl Execution {
    pub fn code(&self) -> &SourceCode {
        &self.code
    }

    pub fn complete(&mut self, result: ExecutionResult) -> Result<(), DomainError> {
        if !matches!(self.state, ExecutionState::Running) {
            return Err(DomainError::InvalidTransition);
        }
        self.state = if result.exit_code == 0 {
            ExecutionState::Succeeded(result)
        } else {
            ExecutionState::Failed(result)
        };
        self.revision += 1;
        Ok(())
    }

    pub fn id(&self) -> ExecutionId {
        self.id
    }

    pub fn runtime(&self) -> Runtime {
        self.runtime
    }

    pub fn queue(
        id: ExecutionId,
        session_id: SessionId,
        step_number: StepNumber,
        code: SourceCode,
        runtime: Runtime,
    ) -> Self {
        Self {
            id,
            session_id,
            step_number,
            code,
            runtime,
            state: ExecutionState::Queued,
            revision: 0,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn session_id(&self) -> &SessionId {
        &self.session_id
    }

    pub fn step_number(&self) -> StepNumber {
        self.step_number
    }

    pub fn start(&mut self) -> Result<(), DomainError> {
        if !matches!(self.state, ExecutionState::Queued) {
            return Err(DomainError::InvalidTransition);
        }
        self.state = ExecutionState::Running;
        self.revision += 1;
        Ok(())
    }

    pub fn state(&self) -> &ExecutionState {
        &self.state
    }
}

impl Eq for Execution {}

impl PartialEq for Execution {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
