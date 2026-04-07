use axum::extract::State;

use crate::shared::{ApiJson, ApiResponse, AppError};

use super::dto::{LoginRequest, RefreshRequest};

/// POST /auth/login - Authenticates user with email/password.
/// Returns JWT access and refresh tokens on successful authentication.
pub async fn login(
    State(state): State<crate::app::AppState>,
    ApiJson(req): ApiJson<LoginRequest>,
) -> Result<ApiResponse<super::dto::LoginResponse>, AppError> {
    let response = state.auth_usecase.login(req).await?;
    Ok(ApiResponse::ok("auth", "Login successful", response))
}

/// POST /auth/refresh - Issues new access token from valid refresh token.
/// Returns new access token if refresh token is valid and not revoked.
pub async fn refresh_token(
    State(state): State<crate::app::AppState>,
    ApiJson(req): ApiJson<RefreshRequest>,
) -> Result<ApiResponse<super::dto::RefreshResponse>, AppError> {
    let response = state.auth_usecase.refresh(req).await?;
    Ok(ApiResponse::ok("auth", "Token refreshed", response))
}

/// POST /auth/logout - Revokes refresh token to log out user.
/// Accepts refresh token in request body and removes it from storage.
pub async fn logout(
    State(state): State<crate::app::AppState>,
    ApiJson(req): ApiJson<RefreshRequest>,
) -> Result<ApiResponse<()>, AppError> {
    state.auth_usecase.logout(req.refresh_token).await?;
    Ok(ApiResponse::ok("auth", "Logout successful", ()))
}
