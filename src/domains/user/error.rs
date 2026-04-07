use thiserror::Error;

/// User domain business rule validation errors.
/// Used when name/email validation fails in DTOs or services.
#[derive(Debug, Error)]
pub enum UserDomainError {
    /// Name is empty after trimming or otherwise invalid.
    #[error("invalid name: {0}")]
    InvalidName(String),

    /// Email format validation failed or missing required parts.
    #[error("invalid email: {0}")]
    InvalidEmail(String),
}
