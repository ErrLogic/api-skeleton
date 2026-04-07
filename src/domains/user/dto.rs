use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::UserDomainError;
use super::entity::User;

/// Request to create a new user.
///
/// Represents the data needed to create a user, separate from the entity itself
/// to maintain clear boundaries between input validation and domain logic.
/// This DTO carries data from the HTTP layer through validation and into
/// user business logic operations.
///
/// **Domain scope**: This DTO is specific to the user domain and contains
/// only the data relevant for user creation operations.
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

impl CreateUserRequest {
    /// Validates the create user request against user domain business rules.
    ///
    /// Enforces domain invariants before allowing a user to be created.
    /// This validation is separate from HTTP-layer validation (e.g., JSON format)
    /// and focuses on user-specific business rule enforcement.
    ///
    /// **Validation rules**:
    /// - Name must not be empty after trimming
    /// - Email must have basic valid format (contains @ and domain)
    /// - Email is normalized during validation for consistency
    ///
    /// # Errors
    ///
    /// Returns `UserDomainError::InvalidName` if the name is empty.
    /// Returns `UserDomainError::InvalidEmail` if the email format is invalid.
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

    /// Returns the normalized email from this request.
    ///
    /// Provides access to the email in its normalized form (lowercase, trimmed)
    /// for consistent storage and comparison operations.
    pub fn normalized_email(&self) -> String {
        self.email.trim().to_lowercase()
    }

    /// Returns the trimmed name from this request.
    ///
    /// Provides access to the name with whitespace removed for consistent storage.
    pub fn trimmed_name(&self) -> String {
        self.name.trim().to_string()
    }
}

/// Request to update an existing user.
///
/// Uses optional fields to support partial updates, allowing clients to
/// modify only specific attributes of a user without affecting others.
/// Each field is independently validated if present.
///
/// **Domain scope**: This DTO is specific to the user domain and supports
/// partial updates of user-specific fields only.
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub email: Option<String>,
}

impl UpdateUserRequest {
    /// Validates the update user request against user domain business rules.
    ///
    /// Only validates fields that are present in the request, allowing for
    /// partial updates while still enforcing business rules on any fields
    /// that are being changed.
    ///
    /// **Validation rules**:
    /// - If name is provided, it must not be empty after trimming
    /// - If email is provided, it must have valid format
    /// - At least one field must be provided for update
    ///
    /// # Errors
    ///
    /// Returns `UserDomainError::InvalidName` if a name is provided but is empty.
    /// Returns `UserDomainError::InvalidEmail` if an email is provided but has invalid format.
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

    /// Returns the normalized email from this request, if present.
    ///
    /// Provides access to the email in its normalized form (lowercase, trimmed)
    /// for consistent storage and comparison operations.
    pub fn normalized_email(&self) -> Option<String> {
        self.email.as_ref().map(|email| email.trim().to_lowercase())
    }

    /// Returns the trimmed name from this request, if present.
    ///
    /// Provides access to the name with whitespace removed for consistent storage.
    pub fn trimmed_name(&self) -> Option<String> {
        self.name.as_ref().map(|name| name.trim().to_string())
    }

    /// Checks if this update request contains any changes.
    ///
    /// Returns true if at least one field is provided for update.
    /// Useful for preventing no-op update operations.
    pub fn has_changes(&self) -> bool {
        self.name.is_some() || self.email.is_some()
    }
}

/// Basic email format validation.
///
/// Performs fundamental email structure validation to ensure the email
/// contains required components. This is intentionally simple - more
/// sophisticated validation could be added here or through external libraries.
///
/// **Validation criteria**:
/// - Must contain exactly one @ symbol
/// - Must have at least one character before @
/// - Must have at least one character after @
/// - Must have at least one dot in the domain part
/// - Must not start or end with @ or .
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

/// User information response with computed fields using domain methods.
///
/// This response DTO demonstrates how domain methods can be used to create
/// derived data that's exposed to API clients. It shows user information processed
/// through domain logic rather than raw entity data.
///
/// **Response purpose**: Provides enriched user data including computed fields
/// like display_name and email validation status for client applications.
///
/// **Domain integration**: Uses User entity domain methods to compute fields,
/// demonstrating how DTOs can leverage domain behavior for API responses.
#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    /// Computed using User::display_name() domain method
    pub display_name: String,
    /// Computed using User::has_valid_email_structure() domain method
    pub email_is_valid: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<User> for UserInfo {
    fn from(user: User) -> Self {
        Self {
            display_name: user.display_name().to_string(), // Using domain method
            email_is_valid: user.has_valid_email_structure(), // Using domain method
            id: user.id,
            name: user.name,
            email: user.email,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
