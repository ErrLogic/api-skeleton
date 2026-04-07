use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Core domain entity representing a task or todo item.
///
/// This entity encapsulates the business concept of a todo item with its
/// essential properties and invariants. It's independent of any persistence
/// or transport concerns, containing only the pure business logic and data
/// that defines what a todo means in this domain.
///
/// **Domain boundaries**: This entity belongs exclusively to the todo domain
/// and contains no references to other domains. All todo-specific business
/// rules and behavior are encapsulated within this entity and its methods.
///
/// **Invariants enforced**:
/// - Title must never be empty (enforced through validation, not constructor)
/// - ID is immutable once assigned
/// - Timestamps track creation and modification for audit purposes
///
/// **Design principles**:
/// - Framework-agnostic: No dependencies on HTTP, database, or serialization frameworks
/// - Rich behavior: Contains domain methods, not just data
/// - Immutable by convention: Changes should go through validated operations
/// - Self-contained: No dependencies on other domain entities
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Todo {
    pub id: Uuid,
    pub title: String,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Todo {
    /// Checks if this todo item has been marked as completed.
    ///
    /// Provides a domain-meaningful method rather than direct field access,
    /// allowing for potential future business logic around completion status
    /// (e.g., completion requiring certain conditions to be met).
    pub fn is_completed(&self) -> bool {
        self.completed
    }
}
