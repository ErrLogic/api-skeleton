use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::{AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateUserRequest, UpdateUserRequest};
use super::entity::User;

/// User business operations interface.
/// Defines CRUD operations with validation and error handling.
/// All methods are async and return AppError on failure.
#[async_trait]
pub trait UserUsecase: Send + Sync {
    /// Creates user after validation and email uniqueness check.
    /// Returns User with generated ID/timestamps, or AppError if validation fails or email exists.
    async fn create(&self, req: CreateUserRequest) -> Result<User, AppError>;

    /// Retrieves user by ID. Returns AppError::NotFound if user doesn't exist.
    async fn get(&self, id: Uuid) -> Result<User, AppError>;

    /// Retrieves paginated users ordered by created_at DESC.
    /// Returns users and total count for pagination metadata.
    async fn list(&self, params: PaginationParams) -> Result<PaginatedResult<User>, AppError>;

    /// Updates user with validated changes. Only provided fields are updated.
    /// Returns AppError::NotFound if user doesn't exist or validation errors.
    async fn update(&self, id: Uuid, req: UpdateUserRequest) -> Result<User, AppError>;

    /// Deletes user permanently. Returns AppError::NotFound if user doesn't exist.
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}

