use crate::executions::domain::execution::model::execution::entity::Execution;
use crate::executions::domain::execution::model::execution::execution_state::ExecutionState;

#[derive(Debug)]
pub struct ExecutionView {
    pub id: uuid::Uuid,
    pub session_id: String,
    pub step_number: u64,
    pub language: &'static str,
    pub version: &'static str,
    pub state: ExecutionState,
}

impl ExecutionView {
    pub fn from_execution(execution: &Execution) -> Self {
        Self {
            id: execution.id().get(),
            session_id: execution.session_id().as_str().to_owned(),
            step_number: execution.step_number().get(),
            language: execution.runtime().language(),
            version: execution.runtime().version(),
            state: execution.state().clone(),
        }
    }
}
