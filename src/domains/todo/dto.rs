use serde::Deserialize;

use super::error::TodoDomainError;

/// Request to create a new todo item.
///
/// Represents the data needed to create a todo, separate from the entity itself
/// to maintain clear boundaries between input validation and domain logic.
/// This DTO carries data from the HTTP layer through validation and into
/// business logic operations within the todo domain.
///
/// **Domain scope**: This DTO is specific to the todo domain and contains
/// only the data relevant for todo creation operations.
#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
}

impl CreateTodoRequest {
    /// Validates the create request against todo domain business rules.
    ///
    /// Enforces domain invariants before allowing a todo to be created.
    /// This validation is separate from HTTP-layer validation (e.g., JSON format)
    /// and focuses on todo-specific business rule enforcement.
    ///
    /// # Errors
    ///
    /// Returns `TodoDomainError::InvalidTitle` if the title doesn't meet business requirements.
    pub fn validate(&self) -> Result<(), TodoDomainError> {
        if self.title.trim().is_empty() {
            return Err(TodoDomainError::InvalidTitle(
                "title cannot be empty".into(),
            ));
        }
        Ok(())
    }
}

/// Request to update an existing todo item.
///
/// Uses optional fields to support partial updates, allowing clients to
/// modify only specific attributes of a todo without affecting others.
/// Each field is independently validated if present.
///
/// **Domain scope**: This DTO is specific to the todo domain and supports
/// partial updates of todo-specific fields only.
#[derive(Debug, Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    pub completed: Option<bool>,
}

impl UpdateTodoRequest {
    /// Validates the update request against todo domain business rules.
    ///
    /// Only validates fields that are present in the request, allowing for
    /// partial updates while still enforcing business rules on any fields
    /// that are being changed.
    ///
    /// # Errors
    ///
    /// Returns `TodoDomainError::InvalidTitle` if a title is provided but doesn't
    /// meet business requirements.
    pub fn validate(&self) -> Result<(), TodoDomainError> {
        if let Some(ref t) = self.title {
            if t.trim().is_empty() {
                return Err(TodoDomainError::InvalidTitle(
                    "title cannot be empty".into(),
                ));
            }
        }
        Ok(())
    }
}
