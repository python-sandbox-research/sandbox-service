use crate::executions::domain::execution::errors::domain_error::DomainError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCode(String);

impl SourceCode {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn new(code: String) -> Result<Self, DomainError> {
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        Ok(Self(code))
    }
}
