use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use thiserror::Error;

use super::{ApiResponse, ValidationError};

/// HTTP transport layer errors with resource context for consistent API responses.
///
/// This error type represents the boundary between the application's business logic
/// and the HTTP transport layer. It receives errors from lower layers (domain,
/// repository) and converts them into appropriate HTTP responses with consistent
/// formatting and status codes.
///
/// Architecture role:
/// - Transport layer: Handles HTTP-specific error concerns (status codes, response format)
/// - Resource-agnostic: Can represent errors for any domain (todos, users, etc.)
/// - Conversion boundary: Receives and transforms errors from business logic layers
/// - Client interface: Provides consistent, user-friendly error messages
///
/// Design principles:
/// - Each variant includes resource context to avoid hardcoding domain names
/// - Validation errors maintain field-level detail for client-side form handling
/// - Internal errors hide implementation details while logging full context
/// - HTTP status codes and response format are handled in the `IntoResponse` impl
#[derive(Debug, Error)]
pub enum AppError {
    #[error("{resource} not found")]
    NotFound { resource: &'static str },

    #[error("validation error")]
    Validation {
        resource: &'static str,
        fields: HashMap<&'static str, String>,
    },

    #[error("internal server error")]
    Internal { resource: &'static str },
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::single_validation("request", "body", rejection.body_text())
    }
}

impl AppError {
    /// Creates a validation error for a single field.
    ///
    /// Convenience method for creating validation errors when only one field
    /// has failed validation, avoiding the need to construct a HashMap manually.
    pub fn single_validation(resource: &'static str, field: &'static str, message: String) -> Self {
        let mut fields = HashMap::new();
        fields.insert(field, message);
        AppError::Validation { resource, fields }
    }

    /// Creates a validation error with multiple field errors.
    ///
    /// Used when multiple fields have validation failures that should be
    /// reported to the client together in a single response.
    pub fn validation_error(resource: &'static str, fields: HashMap<&'static str, String>) -> Self {
        AppError::Validation { resource, fields }
    }

    /// Creates a not found error with resource context.
    pub fn not_found(resource: &'static str) -> Self {
        AppError::NotFound { resource }
    }

    /// Creates an internal server error with resource context.
    pub fn internal(resource: &'static str) -> Self {
        AppError::Internal { resource }
    }
}

/// Conversion trait for repository errors with resource context.
///
/// This trait enables services to convert repository layer errors into transport
/// layer errors while maintaining the resource context. It preserves error
/// semantics while adding the resource information needed for consistent
/// HTTP responses.
///
/// The resource context allows the same repository error types to be used
/// across different domains (todos, users, etc.) while generating appropriate
/// error messages.
pub trait FromRepositoryError<T> {
    fn from_repo_error(resource: &'static str, error: T) -> Self;
}

/// Conversion trait for domain errors with resource context.
///
/// Enables services to convert domain layer business rule violations into
/// transport layer validation errors. This maintains the separation between
/// domain concerns (business rules) and transport concerns (HTTP responses).
///
/// Domain errors typically become validation errors at the HTTP layer since
/// they represent business rule violations that should be reported to the client.
pub trait FromDomainError<T> {
    fn from_domain_error(resource: &'static str, error: T) -> Self;
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            AppError::NotFound { resource } => (
                StatusCode::NOT_FOUND,
                axum::Json(ApiResponse::<serde_json::Value>::not_found(resource)),
            ),
            AppError::Validation { resource, fields } => {
                let errors: Vec<ValidationError> = fields
                    .iter()
                    .map(|(field, message)| ValidationError::new(*field, message.to_owned()))
                    .collect();
                (
                    StatusCode::BAD_REQUEST,
                    axum::Json(ApiResponse::validation(resource, errors)),
                )
            }
            AppError::Internal { resource } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(ApiResponse::<serde_json::Value>::internal_error(resource)),
            ),
        }
        .into_response()
    }
}
