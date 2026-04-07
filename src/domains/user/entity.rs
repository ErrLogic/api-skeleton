use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// User entity with ID, name, email, and timestamps.
/// Email is stored lowercase for consistency. All fields are public.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Converts email to lowercase and trims whitespace in-place.
    pub fn normalize_email(&mut self) {
        self.email = self.email.trim().to_lowercase();
    }

    /// Sets name to trimmed new_name and updates updated_at to current time.
    pub fn update_name(&mut self, new_name: String) {
        self.name = new_name.trim().to_string();
        self.updated_at = Utc::now();
    }

    /// Sets email to trimmed+lowercase new_email and updates updated_at to current time.
    pub fn update_email(&mut self, new_email: String) {
        self.email = new_email.trim().to_lowercase();
        self.updated_at = Utc::now();
    }

    /// Returns true if email contains @ not at start/end and is at least 3 chars long.
    pub fn has_valid_email_structure(&self) -> bool {
        self.email.contains('@')
            && !self.email.starts_with('@')
            && !self.email.ends_with('@')
            && self.email.len() >= 3  // Minimum: a@b
    }

    /// Returns name if non-empty after trim, otherwise returns email.
    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.email
        } else {
            &self.name
        }
    }
}
