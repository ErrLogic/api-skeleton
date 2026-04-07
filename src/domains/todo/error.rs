use thiserror::Error;

/// Todo domain business rule validation errors.
/// Used when title validation fails in DTOs or services.
#[derive(Debug, Error)]
pub enum TodoDomainError {
    #[error("invalid title: {0}")]
    InvalidTitle(String),
}
