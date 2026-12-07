use crate::executions::domain::execution::errors::domain_error::DomainError;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PythonVersion {
    Python311,
    Python312,
    Python313,
    Python314,
    Python315,
}

impl PythonVersion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Python311 => "3.11",
            Self::Python312 => "3.12",
            Self::Python313 => "3.13",
            Self::Python314 => "3.14",
            Self::Python315 => "3.15",
        }
    }
}

impl FromStr for PythonVersion {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "3.11" => Ok(Self::Python311),
            "3.12" => Ok(Self::Python312),
            "3.13" => Ok(Self::Python313),
            "3.14" => Ok(Self::Python314),
            "3.15" => Ok(Self::Python315),
            _ => Err(DomainError::UnsupportedRuntimeVersion),
        }
    }
}
