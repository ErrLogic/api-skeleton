use async_trait::async_trait;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::de::DeserializeOwned;

use crate::response::ApiResponse;
use crate::validation::ValidationError;

/// A JSON extractor that converts parse errors to our `ApiResponse`
/// format. Use in place of `axum::Json<T>` in handler signatures.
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
