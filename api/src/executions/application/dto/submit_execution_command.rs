use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use crate::executions::domain::execution::model::session::session_id::SessionId;

pub struct SubmitExecutionCommand {
    pub session_id: SessionId,
    pub code: SourceCode,
    pub runtime: Runtime,
}
