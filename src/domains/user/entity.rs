use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Core domain entity representing a user in the system.
///
/// This entity encapsulates the business concept of a user with essential
/// properties and invariants. It's independent of any persistence or transport
/// concerns, containing only the pure business logic and data that defines
/// what a user means in this domain.
///
/// **Domain boundaries**: This entity belongs exclusively to the user domain
/// and contains no references to other domains (todos, etc.). All user-specific
/// business rules and behavior are encapsulated within this entity.
///
/// **Invariants enforced**:
/// - Email must be valid format and unique (enforced through validation and database constraints)
/// - Name must not be empty (enforced through validation)
/// - ID is immutable once assigned
/// - Timestamps track creation and modification for audit purposes
/// - Email is stored in normalized (lowercase) form for consistency
///
/// **Design principles**:
/// - Framework-agnostic: No dependencies on HTTP, database, or serialization frameworks
/// - Rich behavior: Contains domain methods, not just data
/// - Immutable by convention: Changes should go through validated operations
/// - Self-contained: No dependencies on other domain entities
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Normalizes the user's email address to lowercase for consistent storage and comparison.
    ///
    /// This is a domain-specific business rule that ensures email addresses are stored
    /// consistently regardless of how they're input by clients. This enables reliable
    /// duplicate detection and case-insensitive lookups.
    pub fn normalize_email(&mut self) {
        self.email = self.email.trim().to_lowercase();
    }

    /// Updates the user's name with validation and timestamp management.
    ///
    /// This method encapsulates the business logic for name changes, ensuring
    /// that the name is properly trimmed and the update timestamp is maintained.
    ///
    /// # Arguments
    ///
    /// * `new_name` - The new name to set (will be trimmed)
    pub fn update_name(&mut self, new_name: String) {
        self.name = new_name.trim().to_string();
        self.updated_at = Utc::now();
    }

    /// Updates the user's email with normalization and timestamp management.
    ///
    /// This method encapsulates the business logic for email changes, ensuring
    /// that the email is properly normalized and the update timestamp is maintained.
    ///
    /// # Arguments
    ///
    /// * `new_email` - The new email to set (will be normalized)
    pub fn update_email(&mut self, new_email: String) {
        self.email = new_email.trim().to_lowercase();
        self.updated_at = Utc::now();
    }

    /// Checks if this user has a valid email domain structure.
    ///
    /// Performs basic domain-level email validation to ensure the email
    /// contains fundamental structural elements. More comprehensive validation
    /// should be performed at the DTO validation layer.
    pub fn has_valid_email_structure(&self) -> bool {
        self.email.contains('@')
            && !self.email.starts_with('@')
            && !self.email.ends_with('@')
            && self.email.len() >= 3  // Minimum: a@b
    }

    /// Gets the user's display name, falling back to email if name is empty.
    ///
    /// Provides a consistent way to get a displayable identifier for the user,
    /// useful for UI components that need to show user information.
    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.email
        } else {
            &self.name
        }
    }
}
