use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

// ---------- entities ----------

/// Domain entity — not coupled to any DB row representation.
/// Invariants: `title` must not be empty.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Todo {
    pub id: Uuid,
    pub title: String,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Todo {
    pub fn is_completed(&self) -> bool {
        self.completed
    }
}

// ---------- commands / DTOs ----------

#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
}

impl CreateTodoRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.title.trim().is_empty() {
            return Err(DomainError::InvalidTitle(
                "title cannot be empty".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    pub completed: Option<bool>,
}

impl UpdateTodoRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if let Some(ref t) = self.title {
            if t.trim().is_empty() {
                return Err(DomainError::InvalidTitle(
                    "title cannot be empty".into(),
                ));
            }
        }
        Ok(())
    }
}

// ---------- domain-level errors ----------

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("invalid title: {0}")]
    InvalidTitle(String),
}
