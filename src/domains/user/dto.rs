use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::UserDomainError;
use super::entity::User;

/// HTTP request data for creating a new user.
/// Contains name and email fields that will be validated.
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

impl CreateUserRequest {
    /// Validates name is non-empty after trim and email format is valid.
    /// Returns UserDomainError::InvalidName or InvalidEmail if validation fails.
    pub fn validate(&self) -> Result<(), UserDomainError> {
        // Validate name
        if self.name.trim().is_empty() {
            return Err(UserDomainError::InvalidName(
                "name cannot be empty".to_string(),
            ));
        }

        // Validate email format
        let normalized_email = self.email.trim().to_lowercase();
        if !is_valid_email_format(&normalized_email) {
            return Err(UserDomainError::InvalidEmail(
                "email must be a valid email address".to_string(),
            ));
        }

        Ok(())
    }

    /// Returns email converted to lowercase and trimmed.
    pub fn normalized_email(&self) -> String {
        self.email.trim().to_lowercase()
    }

    /// Returns name with leading/trailing whitespace removed.
    pub fn trimmed_name(&self) -> String {
        self.name.trim().to_string()
    }
}

/// HTTP request data for updating a user with optional fields.
/// Only non-None fields will be updated in the database.
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub email: Option<String>,
}

impl UpdateUserRequest {
    /// Validates any provided fields (name non-empty, email format valid).
    /// Returns error if validation fails on any provided field.
    pub fn validate(&self) -> Result<(), UserDomainError> {
        // Validate name if provided
        if let Some(ref name) = self.name {
            if name.trim().is_empty() {
                return Err(UserDomainError::InvalidName(
                    "name cannot be empty".to_string(),
                ));
            }
        }

        // Validate email if provided
        if let Some(ref email) = self.email {
            let normalized_email = email.trim().to_lowercase();
            if !is_valid_email_format(&normalized_email) {
                return Err(UserDomainError::InvalidEmail(
                    "email must be a valid email address".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// Returns Some(email lowercase+trimmed) if email is provided, else None.
    pub fn normalized_email(&self) -> Option<String> {
        self.email.as_ref().map(|email| email.trim().to_lowercase())
    }

    /// Returns Some(name trimmed) if name is provided, else None.
    pub fn trimmed_name(&self) -> Option<String> {
        self.name.as_ref().map(|name| name.trim().to_string())
    }

    /// Returns true if at least one field is Some (has a value to update).
    pub fn has_changes(&self) -> bool {
        self.name.is_some() || self.email.is_some()
    }
}

/// Validates email has one @ with non-empty local/domain parts and domain has dot.
/// Returns true if email format is valid, false otherwise.
fn is_valid_email_format(email: &str) -> bool {
    if email.is_empty() || email.len() < 3 {
        return false;
    }

    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }

    let local_part = parts[0];
    let domain_part = parts[1];

    // Local part validation
    if local_part.is_empty() || local_part.starts_with('.') || local_part.ends_with('.') {
        return false;
    }

    // Domain part validation
    if domain_part.is_empty()
        || !domain_part.contains('.')
        || domain_part.starts_with('.')
        || domain_part.ends_with('.') {
        return false;
    }

    // Basic character validation (could be more sophisticated)
    let _valid_chars = |c: char| c.is_alphanumeric() || ".!#$%&'*+-/=?^_`{|}~".contains(c);
    local_part.chars().all(|c| c.is_alphanumeric() || ".!#$%&'*+-/=?^_`{|}~".contains(c))
        && domain_part.chars().all(|c| c.is_alphanumeric() || ".-".contains(c))
}

/// HTTP response with user data plus computed display_name and email_is_valid fields.
/// Uses User entity methods to calculate derived values.
#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub display_name: String,
    pub email_is_valid: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<User> for UserInfo {
    fn from(user: User) -> Self {
        Self {
            display_name: user.display_name().to_string(),
            email_is_valid: user.has_valid_email_structure(),
            id: user.id,
            name: user.name,
            email: user.email,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
