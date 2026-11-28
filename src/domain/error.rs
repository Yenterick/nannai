use std::fmt;

#[derive(Debug)]
pub enum DomainError {
    Cache(String),
    Serialization(String),
    Internal(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::Cache(msg) => write!(f, "cache error: {msg}"),
            DomainError::Serialization(msg) => write!(f, "serialization error: {msg}"),
            DomainError::Internal(msg) => write!(f, "internal error: {msg}"),
        }
    }
}

impl std::error::Error for DomainError {}

impl From<String> for DomainError {
    fn from(err: String) -> Self {
        DomainError::Internal(err)
    }
}
