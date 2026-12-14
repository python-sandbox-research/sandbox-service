use crate::executions::domain::execution::errors::domain_error::DomainError;
use crate::executions::domain::execution::model::code::languages::python::python_version::PythonVersion;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    Python(PythonVersion),
}

impl Runtime {
    pub fn new(language: &str, version: &str) -> Result<Self, DomainError> {
        match language {
            "python" => Ok(Self::Python(version.parse()?)),
            _ => Err(DomainError::UnsupportedLanguage),
        }
    }

    pub fn language(self) -> &'static str {
        match self {
            Self::Python(_) => "python",
        }
    }

    pub fn version(self) -> &'static str {
        match self {
            Self::Python(version) => version.as_str(),
        }
    }
}
