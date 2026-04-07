use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Todo entity with ID, title, completion status, owner, and timestamps.
/// All fields are public. user_id enforces multi-tenant ownership.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Todo {
    pub id: Uuid,
    pub title: String,
    pub completed: bool,
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Todo {
    /// Returns true if todo.completed is true.
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Returns true if todo belongs to the specified user.
    /// Used for ownership validation in services.
    pub fn is_owned_by(&self, user_id: Uuid) -> bool {
        self.user_id == user_id
    }
}
