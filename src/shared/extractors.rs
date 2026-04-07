use async_trait::async_trait;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::de::DeserializeOwned;

use super::{ApiResponse, ValidationError};

/// Custom JSON extractor that provides consistent error formatting for API responses.
///
/// This extractor wraps Axum's built-in JSON parsing with custom error handling
/// that produces consistent API response formats. It ensures that JSON parsing
/// errors are presented to clients in the same structured format as validation
/// errors and other application errors.
///
/// Architecture role:
/// - **HTTP boundary**: Handles the transition from raw HTTP to typed Rust data
/// - **Error consistency**: Ensures all parsing errors follow the same response format
/// - **Client experience**: Provides predictable error responses for invalid JSON
/// - **Framework abstraction**: Hides Axum-specific error types from handlers
///
/// **Usage**: Replace `axum::Json<T>` with `ApiJson<T>` in handler function signatures
/// to get consistent error handling across the API.
///
/// **Error handling**: JSON parsing failures (malformed JSON, type mismatches, etc.)
/// are automatically converted to structured validation error responses instead of
/// Axum's default plain-text error messages.
pub struct ApiJson<T>(pub T);

#[async_trait]
impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = JsonParseError;

    async fn from_request(
        req: Request,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(ApiJson(value)),
            Err(rejection) => Err(JsonParseError(rejection)),
        }
    }
}

/// JSON parsing error wrapper that converts Axum's JSON rejection to structured API responses.
///
/// This type bridges the gap between Axum's internal error handling and the
/// application's consistent response format, ensuring that JSON parsing failures
/// are presented to clients in the same structured way as business logic errors.
#[derive(Debug)]
pub struct JsonParseError(JsonRejection);

impl IntoResponse for JsonParseError {
    fn into_response(self) -> Response {
        let body = self.0.body_text();
        let resp = ApiResponse::<()>::validation(
            "json",
            vec![ValidationError::new("body", body)],
        );
        (StatusCode::BAD_REQUEST, axum::Json(resp)).into_response()
    }
}
