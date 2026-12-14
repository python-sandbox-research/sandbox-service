use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use std::collections::HashMap;

#[derive(Default)]
pub struct InMemoryExecutionStore {
    pub executions: HashMap<ExecutionId, Execution>,
    pub outbox: Vec<Execution>,
}
