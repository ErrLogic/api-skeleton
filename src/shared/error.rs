use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use thiserror::Error;

use super::{ApiResponse, ValidationError};

/// HTTP response errors with resource context.
/// Converts to appropriate HTTP status codes and JSON responses.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("{resource} not found")]
    NotFound { resource: &'static str },

    #[error("validation error")]
    Validation {
        resource: &'static str,
        fields: HashMap<&'static str, String>,
    },

    #[error("access forbidden")]
    Forbidden { resource: &'static str },

    #[error("internal server error")]
    Internal { resource: &'static str },
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::single_validation("request", "body", rejection.body_text())
    }
}

impl AppError {
    /// Creates validation error for a single field.
    pub fn single_validation(resource: &'static str, field: &'static str, message: String) -> Self {
        let mut fields = HashMap::new();
        fields.insert(field, message);
        AppError::Validation { resource, fields }
    }

    /// Creates validation error with multiple field errors for single response.
    pub fn validation_error(resource: &'static str, fields: HashMap<&'static str, String>) -> Self {
        AppError::Validation { resource, fields }
    }

    /// Creates a not found error with resource context.
    pub fn not_found(resource: &'static str) -> Self {
        AppError::NotFound { resource }
    }

    /// Creates a forbidden error with resource context.
    pub fn forbidden(resource: &'static str) -> Self {
        AppError::Forbidden { resource }
    }

    /// Creates an internal server error with resource context.
    pub fn internal(resource: &'static str) -> Self {
        AppError::Internal { resource }
    }
}

/// Converts repository errors to AppError with resource context.
/// Used by services to transform database errors into HTTP errors.
pub trait FromRepositoryError<T> {
    fn from_repo_error(resource: &'static str, error: T) -> Self;
}

/// Converts domain validation errors to AppError with resource context.
/// Used by services to transform business rule violations into HTTP validation errors.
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
            AppError::Forbidden { resource } => (
                StatusCode::FORBIDDEN,
                axum::Json(ApiResponse::<serde_json::Value>::forbidden(resource)),
            ),
            AppError::Internal { resource } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(ApiResponse::<serde_json::Value>::internal_error(resource)),
            ),
        }
        .into_response()
    }
}
