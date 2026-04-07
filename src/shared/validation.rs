use serde::Serialize;

/// Structured validation error for client-side field-level error handling.
///
/// This type provides a consistent format for communicating validation failures
/// to API clients, enabling them to display field-specific error messages in
/// forms and user interfaces. Each error targets a specific field and provides
/// a human-readable message explaining what went wrong.
///
/// Architecture role:
/// - **Client interface**: Defines the error format exposed in HTTP responses
/// - **Field mapping**: Associates errors with specific input fields for UI feedback
/// - **Serialization boundary**: Converts internal validation failures to JSON
/// - **User experience**: Enables rich client-side validation feedback
///
/// **Usage pattern**: Domain validation errors and HTTP parsing errors get converted
/// into collections of ValidationError instances, which are then serialized into
/// structured JSON responses for client consumption.
#[derive(Debug, Serialize, Clone)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl ValidationError {
    /// Creates a new validation error with field name and descriptive message.
    ///
    /// Accepts any types that can be converted to String for convenience,
    /// allowing both string literals and owned strings to be used when
    /// constructing validation errors throughout the application.
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}
