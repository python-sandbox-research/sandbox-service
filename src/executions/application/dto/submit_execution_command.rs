use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;

pub struct SubmitExecutionCommand {
    pub code: SourceCode,
    pub runtime: Runtime,
}
