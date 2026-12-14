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
