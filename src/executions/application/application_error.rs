use crate::executions::domain::execution::errors::domain_error::DomainError;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use std::fmt;

#[derive(Debug)]
pub enum ApplicationError {
    Domain(DomainError),
    Repository(RepositoryError),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(e) => e.fmt(f),
            Self::Repository(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ApplicationError {}

impl From<DomainError> for ApplicationError {
    fn from(e: DomainError) -> Self {
        Self::Domain(e)
    }
}

impl From<RepositoryError> for ApplicationError {
    fn from(e: RepositoryError) -> Self {
        Self::Repository(e)
    }
}
