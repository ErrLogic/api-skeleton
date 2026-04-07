use serde::Deserialize;

use super::error::TodoDomainError;

/// HTTP request data for creating a new todo.
/// Contains title field that will be validated.
#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
}

impl CreateTodoRequest {
    /// Validates title is non-empty after trimming whitespace.
    /// Returns TodoDomainError::InvalidTitle if title is empty.
    pub fn validate(&self) -> Result<(), TodoDomainError> {
        if self.title.trim().is_empty() {
            return Err(TodoDomainError::InvalidTitle(
                "title cannot be empty".into(),
            ));
        }
        Ok(())
    }
}

/// HTTP request data for updating a todo with optional fields.
/// Only non-None fields will be updated in the database.
#[derive(Debug, Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    pub completed: Option<bool>,
}

impl UpdateTodoRequest {
    /// Validates provided title is non-empty after trimming.
    /// Returns error if title is provided but empty.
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
