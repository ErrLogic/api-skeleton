use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::{AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;

/// Todo business operations interface.
/// ALL operations require user_id for multi-tenant security.
/// Defines CRUD operations with validation and error handling.
#[async_trait]
pub trait TodoUsecase: Send + Sync {
    /// Creates todo for specified user after validating title is non-empty.
    async fn create(&self, user_id: Uuid, req: CreateTodoRequest) -> Result<Todo, AppError>;

    /// Retrieves paginated todos owned by user, ordered by created_at DESC.
    async fn list_paginated(&self, user_id: Uuid, params: PaginationParams) -> Result<PaginatedResult<Todo>, AppError>;

    /// Retrieves todo by ID if owned by user. Returns AppError::NotFound if not owned or missing.
    async fn get(&self, id: Uuid, user_id: Uuid) -> Result<Todo, AppError>;

    /// Updates todo with validated changes if owned by user. Only provided fields are updated.
    async fn update(&self, id: Uuid, user_id: Uuid, req: UpdateTodoRequest) -> Result<Todo, AppError>;

    /// Deletes todo if owned by user. Returns AppError::NotFound if not owned or missing.
    async fn delete(&self, id: Uuid, user_id: Uuid) -> Result<(), AppError>;
}
