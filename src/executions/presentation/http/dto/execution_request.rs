use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::domain::execution::errors::domain_error::DomainError;
use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionRequest {
    pub code: String,
    pub language: String,
    pub version: String,
}

impl TryFrom<ExecutionRequest> for SubmitExecutionCommand {
    type Error = DomainError;
    fn try_from(request: ExecutionRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            code: SourceCode::new(request.code)?,
            runtime: Runtime::new(&request.language, &request.version)?,
        })
    }
}
