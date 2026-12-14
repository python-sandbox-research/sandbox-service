use crate::executions::application::use_cases::get_execution::GetExecution;
use crate::executions::application::use_cases::submit_execution::SubmitExecution;

#[derive(Clone)]
pub struct HttpState {
    pub submit_execution: SubmitExecution,
    pub get_execution: GetExecution,
}
