use crate::executions::application::dto::submit_execution_command::SubmitExecutionCommand;
use crate::executions::domain::execution::errors::domain_error::DomainError;
use crate::executions::domain::execution::model::code::common::runtime::Runtime;
use crate::executions::domain::execution::model::code::common::source_code::SourceCode;
use crate::executions::domain::execution::model::session::session_id::SessionId;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionRequest {
    pub session_id: String,
    pub code: String,
    pub language: String,
    pub version: String,
}

impl TryFrom<ExecutionRequest> for SubmitExecutionCommand {
    type Error = DomainError;
    fn try_from(request: ExecutionRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            session_id: SessionId::new(request.session_id)?,
            code: SourceCode::new(request.code)?,
            runtime: Runtime::new(&request.language, &request.version)?,
        })
    }
}
