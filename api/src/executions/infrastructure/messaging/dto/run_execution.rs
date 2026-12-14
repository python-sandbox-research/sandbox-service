use crate::executions::domain::execution::model::execution::entity::Execution;
use serde::Serialize;

#[derive(Serialize)]
pub struct RunExecution<'a> {
    pub schema_version: u8,
    pub message_id: String,
    pub execution_id: uuid::Uuid,
    pub session_id: &'a str,
    pub step_number: u64,
    pub code: &'a str,
    pub language: &'a str,
    pub version: &'a str,
}

impl<'a> From<&'a Execution> for RunExecution<'a> {
    fn from(execution: &'a Execution) -> Self {
        Self {
            schema_version: 2,
            message_id: execution.id().get().to_string(),
            execution_id: execution.id().get(),
            session_id: execution.session_id().as_str(),
            step_number: execution.step_number().get(),
            code: execution.code().as_str(),
            language: execution.runtime().language(),
            version: execution.runtime().version(),
        }
    }
}
