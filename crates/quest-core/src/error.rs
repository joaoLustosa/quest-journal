use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DomainError {
    EmptyTitle,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTitle => write!(f, "Titles cannot be empty."),
        }
    }
}

impl Error for DomainError {}

pub(crate) fn validate_title(title: impl Into<String>) -> Result<String, DomainError> {
    let title = title.into();
    let title = title.trim().to_owned();

    if title.is_empty() {
        return Err(DomainError::EmptyTitle);
    }

    Ok(title)
}
