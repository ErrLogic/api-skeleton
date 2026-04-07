use async_trait::async_trait;

use crate::shared::AppError;

use super::dto::{LoginRequest, LoginResponse, RefreshRequest, RefreshResponse};

/// Authentication business operations interface.
/// Handles login, token refresh, and logout with JWT tokens and Redis storage.
#[async_trait]
pub trait AuthUsecase: Send + Sync {
    /// Authenticates user with email/password and returns JWT tokens.
    /// Stores refresh token in Redis for validation and logout capability.
    async fn login(&self, req: LoginRequest) -> Result<LoginResponse, AppError>;

    /// Generates new access token from valid refresh token.
    /// Validates refresh token exists in Redis before issuing new access token.
    async fn refresh(&self, req: RefreshRequest) -> Result<RefreshResponse, AppError>;

    /// Invalidates refresh token by removing from Redis.
    /// Effectively logs out user by preventing token refresh.
    async fn logout(&self, refresh_token: String) -> Result<(), AppError>;
}
