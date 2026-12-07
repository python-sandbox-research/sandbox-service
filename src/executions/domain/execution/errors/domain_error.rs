use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum DomainError {
    EmptyCode,
    UnsupportedLanguage,
    UnsupportedRuntimeVersion,
    InvalidTransition,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyCode => "code must not be empty",
            Self::UnsupportedLanguage => "unsupported language",
            Self::UnsupportedRuntimeVersion => "unsupported runtime version",
            Self::InvalidTransition => "execution transition is not allowed",
        })
    }
}

impl std::error::Error for DomainError {}
