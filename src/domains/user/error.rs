use thiserror::Error;

/// Pure domain layer errors representing user business rule violations.
///
/// These errors capture violations of user domain invariants and business rules
/// without any knowledge of how they'll be presented to users or converted
/// to HTTP responses. They focus solely on what went wrong from a user business
/// logic perspective.
///
/// **Domain scope**: These errors are specific to the user domain and represent
/// only user-related business rule violations. They have no dependencies on
/// other domains or cross-cutting concerns.
///
/// **Architecture role**:
/// - Domain layer: Represents user business rule violations, not technical failures
/// - Conversion boundary: Transformed into transport layer errors by user services
/// - Business-focused: Error messages describe user business concepts
/// - Framework-agnostic: No dependencies on HTTP status codes or response formats
///
/// **Error categories**:
/// - Input validation: Name and email format violations
/// - Business rules: User-specific constraints and requirements
#[derive(Debug, Error)]
pub enum UserDomainError {
    /// User name is invalid (empty, too long, contains invalid characters, etc.).
    ///
    /// This error indicates that the provided name doesn't meet the user domain's
    /// business requirements for valid user names.
    #[error("invalid name: {0}")]
    InvalidName(String),

    /// User email is invalid (malformed, missing required parts, etc.).
    ///
    /// This error indicates that the provided email doesn't meet the user domain's
    /// business requirements for valid email addresses. This is separate from
    /// uniqueness constraints, which are handled at the repository/database level.
    #[error("invalid email: {0}")]
    InvalidEmail(String),
}
