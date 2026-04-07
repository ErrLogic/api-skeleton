use thiserror::Error;

/// Pure domain layer errors representing todo business rule violations.
///
/// These errors capture violations of todo domain invariants and business rules
/// without any knowledge of how they'll be presented to users or converted
/// to HTTP responses. They focus solely on what went wrong from a todo business
/// logic perspective.
///
/// **Domain scope**: These errors are specific to the todo domain and represent
/// only todo-related business rule violations. They have no dependencies on
/// other domains or cross-cutting concerns.
///
/// **Architecture role**:
/// - Domain layer: Represents todo business rule violations, not technical failures
/// - Conversion boundary: Transformed into transport layer errors by todo services
/// - Business-focused: Error messages describe todo business concepts
/// - Framework-agnostic: No dependencies on HTTP status codes or response formats
#[derive(Debug, Error)]
pub enum TodoDomainError {
    #[error("invalid title: {0}")]
    InvalidTitle(String),
}
