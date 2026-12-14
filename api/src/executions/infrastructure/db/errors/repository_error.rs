use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use sea_orm::DbErr;

impl From<DbErr> for RepositoryError {
    fn from(error: DbErr) -> Self {
        eprintln!("PostgreSQL operation failed: {error}");
        Self::Unavailable
    }
}
