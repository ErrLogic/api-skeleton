use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use thiserror::Error;

use crate::domain::DomainError;
use crate::repository::RepositoryError;
use crate::response::ApiResponse;
use crate::validation::ValidationError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,

    #[error("validation error")]
    Validation {
        fields: HashMap<&'static str, String>,
    },

    #[error("internal server error")]
    Internal,
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::single_validation("body", rejection.body_text())
    }
}

impl AppError {
    pub fn single_validation(field: &'static str, message: String) -> Self {
        let mut fields = HashMap::new();
        fields.insert(field, message);
        AppError::Validation { fields }
    }

    pub fn validation_error(fields: HashMap<&'static str, String>) -> Self {
        AppError::Validation { fields }
    }
}

impl From<RepositoryError> for AppError {
    fn from(e: RepositoryError) -> Self {
        match e {
            RepositoryError::NotFound => AppError::NotFound,
            RepositoryError::Internal(_) => AppError::Internal,
        }
    }
}

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        AppError::Validation {
            fields: [("title", e.to_string())].into_iter().collect(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                axum::Json(ApiResponse::<serde_json::Value>::not_found("todos")),
            ),
            AppError::Validation { fields } => {
                let errors: Vec<ValidationError> = fields
                    .iter()
                    .map(|(field, message)| ValidationError::new(*field, message.to_owned()))
                    .collect();
                (
                    StatusCode::BAD_REQUEST,
                    axum::Json(ApiResponse::validation(
                        "todos",
                        errors,
                    )),
                )
            },
            AppError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(ApiResponse::<serde_json::Value>::internal_error("todos")),
            ),
        }
        .into_response()
    }
}
