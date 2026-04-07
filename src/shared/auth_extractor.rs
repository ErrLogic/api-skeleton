use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use jsonwebtoken::{decode, DecodingKey, Validation};
use uuid::Uuid;

use crate::shared::{ApiResponse, JwtClaims, JwtConfig};

/// Authenticated user extracted from JWT token.
/// Contains user_id for authorization checks and ownership enforcement.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
}

/// Authentication extraction errors.
/// Maps to appropriate HTTP status codes for security.
#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    InvalidToken,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match self {
            AuthError::MissingToken => StatusCode::UNAUTHORIZED,
            AuthError::InvalidToken => StatusCode::UNAUTHORIZED,
        };

        let response = ApiResponse::<serde_json::Value>::internal_error("auth");
        (status, axum::Json(response)).into_response()
    }
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract Authorization header
        let auth_header = parts
            .headers
            .get("Authorization")
            .ok_or(AuthError::MissingToken)?
            .to_str()
            .map_err(|_| AuthError::InvalidToken)?;

        // Check Bearer prefix
        if !auth_header.starts_with("Bearer ") {
            return Err(AuthError::InvalidToken);
        }

        let token = &auth_header[7..]; // Remove "Bearer " prefix

        // Load JWT config from environment
        let jwt_config = JwtConfig::from_env().map_err(|_| AuthError::InvalidToken)?;

        // Decode and validate JWT token
        let token_data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(jwt_config.secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AuthError::InvalidToken)?;

        // Verify this is an access token
        if token_data.claims.token_type != "access" {
            return Err(AuthError::InvalidToken);
        }

        // Parse user_id from claims
        let user_id = Uuid::parse_str(&token_data.claims.sub)
            .map_err(|_| AuthError::InvalidToken)?;

        Ok(AuthUser { user_id })
    }
}
