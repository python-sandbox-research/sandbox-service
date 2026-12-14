use crate::executions::domain::execution::model::execution::execution_result::ExecutionResult;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionState {
    Queued,
    Running,
    Succeeded(ExecutionResult),
    Failed(ExecutionResult),
}
