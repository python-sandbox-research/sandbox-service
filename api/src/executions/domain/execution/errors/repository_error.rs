use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum RepositoryError {
    Full,
    NotFound,
    Conflict,
    Unavailable,
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Full => "execution storage is full",
            Self::NotFound => "execution not found",
            Self::Conflict => "execution has changed since it was loaded",
            Self::Unavailable => "execution storage is unavailable",
        })
    }
}

impl std::error::Error for RepositoryError {}
