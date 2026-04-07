use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use super::ValidationError;

/// Standardized JSON response envelope for all API endpoints.
///
/// This response wrapper ensures consistent API communication patterns across all
/// endpoints, providing predictable response structures for client applications.
/// It establishes a clear contract between the API and its consumers, enabling
/// robust client-side error handling and data processing.
///
/// Architecture role:
/// - API consistency: Ensures all endpoints return responses in the same format
/// - Client contract: Provides predictable response structure for API consumers
/// - Error standardization: Unifies success and error response patterns
/// - Developer experience: Makes API responses easy to parse and handle
///
/// Design principles:
/// - Always include outcome status for programmatic handling
/// - Provide human-readable messages for user interfaces
/// - Include resource context (attribute) for client-side routing
/// - Consistent error format enables generic error handling
/// - Data payload is typed for compile-time safety
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    /// Resource type identifier for client-side routing and context.
    ///
    /// Short, machine-readable name (e.g., "todos", "users") that helps
    /// clients understand what type of resource this response concerns.
    pub attribute: &'static str,

    /// High-level operation outcome indicator.
    ///
    /// Machine-readable status that enables programmatic response handling:
    /// - "success": Operation completed successfully
    /// - "created": New resource was created successfully
    /// - "error": Operation failed due to client or server error
    pub status: &'static str,

    /// Human-readable operation summary for user interfaces.
    ///
    /// Descriptive message that can be displayed directly to users
    /// or used for logging and debugging purposes.
    pub message: String,

    /// Typed response payload, present on successful operations.
    ///
    /// Contains the actual data requested or created. Set to `null`
    /// for error responses and operations that don't return data.
    pub data: Option<T>,

    /// Structured validation and error details.
    ///
    /// Always present in responses - empty array for successful operations,
    /// populated with detailed error information for failed operations.
    /// Enables field-level error handling in client applications.
    pub errors: Vec<ValidationError>,
}

impl<T: Serialize> ApiResponse<T> {
    /// Creates a successful response with data payload.
    ///
    /// Used for operations that retrieve or process data successfully,
    /// such as GET requests or successful data transformations.
    pub fn ok(
        attribute: &'static str,
        message: impl Into<String>,
        data: T,
    ) -> Self {
        Self {
            attribute,
            status: "success",
            message: message.into(),
            data: Some(data),
            errors: Vec::new(),
        }
    }

    /// Creates a resource creation success response.
    ///
    /// Used specifically for POST requests that successfully create new
    /// resources, providing the created entity back to the client.
    pub fn created(
        attribute: &'static str,
        message: impl Into<String>,
        data: T,
    ) -> Self {
        Self {
            attribute,
            status: "created",
            message: message.into(),
            data: Some(data),
            errors: Vec::new(),
        }
    }

    /// Creates a successful response without data payload.
    ///
    /// Used for operations that complete successfully but don't need to
    /// return data, such as DELETE requests or fire-and-forget operations.
    pub fn no_content(attribute: &'static str, message: impl Into<String>) -> Self {
        Self {
            attribute,
            status: "success",
            message: message.into(),
            data: None,
            errors: Vec::new(),
        }
    }

    /// Creates a "not found" error response.
    ///
    /// Used when clients request resources that don't exist, providing
    /// a consistent 404-style response in the standard format.
    pub fn not_found(attribute: &'static str) -> Self {
        Self {
            attribute,
            status: "error",
            message: "Record not found".into(),
            data: None,
            errors: Vec::new(),
        }
    }

    /// Creates a forbidden error response.
    /// Used when authenticated users don't have permission to access a resource.
    pub fn forbidden(attribute: &'static str) -> Self {
        Self {
            attribute,
            status: "error",
            message: "Access forbidden".into(),
            data: None,
            errors: Vec::new(),
        }
    }

    /// Creates a validation error response with field-level details.
    ///
    /// Used when client input fails business rule validation, providing
    /// structured error information for each field that failed validation.
    pub fn validation(
        attribute: &'static str,
        errors: Vec<ValidationError>,
    ) -> Self {
        Self {
            attribute,
            status: "error",
            message: "Validation failed".into(),
            data: None,
            errors,
        }
    }

    /// Creates an internal server error response.
    ///
    /// Used when unexpected system errors occur, providing a generic
    /// error response that doesn't expose internal implementation details.
    pub fn internal_error(attribute: &'static str) -> Self {
        Self {
            attribute,
            status: "error",
            message: "An internal server error occurred".into(),
            data: None,
            errors: Vec::new(),
        }
    }

    /// Maps response status to appropriate HTTP status code.
    ///
    /// Translates the application-level status into proper HTTP semantics
    /// for correct client and intermediary (proxy, cache) behavior.
    fn status_code(&self) -> StatusCode {
        match self.status {
            "success" => StatusCode::OK,
            "created" => StatusCode::CREATED,
            _ => StatusCode::BAD_REQUEST,
        }
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        (self.status_code(), axum::Json(self)).into_response()
    }
}
