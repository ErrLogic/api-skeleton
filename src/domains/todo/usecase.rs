use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::{AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;

/// Todo business operations interface.
/// Defines CRUD operations with validation and error handling.
/// All methods are async and return AppError on failure.
#[async_trait]
pub trait TodoUsecase: Send + Sync {
    /// Creates todo after validating title is non-empty.
    /// Returns Todo with generated ID/timestamps, or AppError if validation fails.
    async fn create(&self, req: CreateTodoRequest) -> Result<Todo, AppError>;

    /// Retrieves paginated todos ordered by created_at DESC.
    /// Returns todos and total count for pagination metadata.
    async fn list_paginated(&self, params: PaginationParams) -> Result<PaginatedResult<Todo>, AppError>;

    /// Retrieves todo by ID. Returns AppError::NotFound if todo doesn't exist.
    async fn get(&self, id: Uuid) -> Result<Todo, AppError>;

    /// Updates todo with validated changes. Only provided fields are updated.
    /// Returns AppError::NotFound if todo doesn't exist or validation errors.
    async fn update(
        &self,
        id: Uuid,
        req: UpdateTodoRequest,
    ) -> Result<Todo, AppError>;

    /// Deletes todo permanently. Returns AppError::NotFound if todo doesn't exist.
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
