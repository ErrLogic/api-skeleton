use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::{AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateUserRequest, UpdateUserRequest};
use super::entity::User;

/// User business operations interface.
/// Public: create, get, list. Protected: update, delete (self-only).
/// All methods are async and return AppError on failure.
#[async_trait]
pub trait UserUsecase: Send + Sync {
    /// Creates user after validation and email uniqueness check.
    /// PUBLIC - No authentication required.
    async fn create(&self, req: CreateUserRequest) -> Result<User, AppError>;

    /// Retrieves user by ID. PUBLIC - No authentication required.
    async fn get(&self, id: Uuid) -> Result<User, AppError>;

    /// Retrieves paginated users. PUBLIC - No authentication required.
    async fn list(&self, params: PaginationParams) -> Result<PaginatedResult<User>, AppError>;

    /// Updates user with validated changes. PROTECTED - Only the same authenticated user.
    /// Enforces auth_user_id == id, returns 403 Forbidden if different.
    async fn update(&self, id: Uuid, req: UpdateUserRequest, auth_user_id: Uuid) -> Result<User, AppError>;

    /// Deletes user permanently. PROTECTED - Only the same authenticated user.
    /// Enforces auth_user_id == id, returns 403 Forbidden if different.
    async fn delete(&self, id: Uuid, auth_user_id: Uuid) -> Result<(), AppError>;
}

