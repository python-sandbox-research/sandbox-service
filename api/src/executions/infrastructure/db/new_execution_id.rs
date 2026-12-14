use crate::executions::domain::execution::errors::repository_error::RepositoryError;
use uuid::Uuid;

pub fn new_execution_id() -> Result<Uuid, RepositoryError> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| RepositoryError::Unavailable)?;
    Ok(Uuid::new_v8(bytes))
}
