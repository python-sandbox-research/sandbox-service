use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::executions::application::application_error::ApplicationError;
use crate::executions::domain::execution::errors::domain_error::DomainError;
use crate::executions::domain::execution::errors::repository_error::RepositoryError;

impl IntoResponse for ApplicationError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApplicationError::Domain(
                DomainError::EmptyCode
                | DomainError::InvalidSessionId
                | DomainError::UnsupportedLanguage
                | DomainError::UnsupportedRuntimeVersion,
            ) => StatusCode::UNPROCESSABLE_ENTITY,
            ApplicationError::Domain(DomainError::InvalidTransition)
            | ApplicationError::Repository(RepositoryError::Conflict) => StatusCode::CONFLICT,
            ApplicationError::Repository(RepositoryError::NotFound) => StatusCode::NOT_FOUND,
            ApplicationError::Repository(RepositoryError::Full | RepositoryError::Unavailable) => {
                StatusCode::SERVICE_UNAVAILABLE
            }
        };
        (status, self.to_string()).into_response()
    }
}
