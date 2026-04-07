use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::validation::ValidationError;

/// Consistent JSON response for every endpoint.
///
/// Success (200 OK):
/// ```json
/// {
///   "attribute": "todos",
///   "status": "success",
///   "message": "Todos retrieved",
///   "data": [...],
///   "errors": []
/// }
/// ```
///
/// Created (201):
/// ```json
/// {
///   "attribute": "todos",
///   "status": "created",
///   "message": "Todo created",
///   "data": { ... },
///   "errors": []
/// }
/// ```
///
/// Validation error (400):
/// ```json
/// {
///   "attribute": "todos",
///   "status": "error",
///   "message": "Validation failed",
///   "data": null,
///   "errors": [
///     {
///       "field": "title",
///       "message": "cannot be empty"
///     }
///   ]
/// }
/// ```
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    /// Short machine-readable resource name (e.g. `"todos"`, `"users"`).
    pub attribute: &'static str,
    /// High-level outcome: `"success"`, `"created"`, or `"error"`.
    pub status: &'static str,
    /// Human-readable summary.
    pub message: String,
    /// Present on success, `null` otherwise.
    pub data: Option<T>,
    /// Always serialised — empty array on success, error details on failure.
    pub errors: Vec<ValidationError>,
}

impl<T: Serialize> ApiResponse<T> {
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

    pub fn no_content(attribute: &'static str, message: impl Into<String>) -> Self {
        Self {
            attribute,
            status: "success",
            message: message.into(),
            data: None,
            errors: Vec::new(),
        }
    }

    pub fn not_found(attribute: &'static str) -> Self {
        Self {
            attribute,
            status: "error",
            message: "Record not found".into(),
            data: None,
            errors: Vec::new(),
        }
    }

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

    pub fn internal_error(attribute: &'static str) -> Self {
        Self {
            attribute,
            status: "error",
            message: "An internal server error occurred".into(),
            data: None,
            errors: Vec::new(),
        }
    }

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
