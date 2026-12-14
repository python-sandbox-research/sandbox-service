use crate::executions::domain::execution::model::execution::execution_id::ExecutionId;
use lapin::message::Delivery;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionFinished {
    pub execution_id: Uuid,
    pub session_id: String,
    pub step_number: u64,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

impl ExecutionFinished {
    pub fn decode(delivery: &Delivery) -> Option<(ExecutionId, Self)> {
        if delivery.data.len() > 1024 * 1024
            || delivery.properties.kind().as_ref()?.as_str() != "execution.result.v1"
        {
            return None;
        }
        let message: Self = serde_json::from_slice(&delivery.data).ok()?;
        let id = ExecutionId::new(message.execution_id)?;
        if delivery.properties.message_id().as_ref()?.as_str() != message.execution_id.to_string()
            || message.stdout.contains('\0')
            || message.stderr.contains('\0')
        {
            return None;
        }
        Some((id, message))
    }
}
