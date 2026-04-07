use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::{AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;

/// Abstract interface for todo-related business operations.
///
/// This trait defines the complete set of business operations available for
/// the todo domain without coupling handlers to specific implementations.
/// It serves as the contract between the HTTP layer and todo business logic,
/// enabling dependency inversion and supporting multiple implementations
/// (production services, test doubles, different business logic variants).
///
/// **Domain scope**: This usecase is specific to the todo domain and defines
/// only todo-related business operations. It has no knowledge of other domains
/// or cross-cutting concerns beyond shared error types.
///
/// **Architecture role**:
/// - Abstraction barrier: Handlers depend on this trait, not concrete todo services
/// - Business interface: Exposes todo domain operations, not implementation details
/// - Testing seam: Allows easy mocking and stubbing for unit tests
/// - Implementation flexibility: Multiple implementations can satisfy this contract
///
/// **Pagination**: Uses shared pagination components (`PaginationParams`, `PaginatedResult`)
/// for consistent API contracts across all domains. This eliminates duplication and
/// ensures predictable pagination behavior for API consumers.
///
/// **Design principles**:
/// - Operations are todo business-focused (create, update, etc.) not technical (save, find)
/// - Error handling uses transport layer errors (AppError) for consistency with handlers
/// - Async by default: All operations may involve I/O (database, external services)
/// - Immutable semantics: Operations return new state rather than modifying in place
///
/// **Usage pattern**:
/// Handlers receive `Arc<dyn TodoUsecase>` and call methods to perform todo business operations,
/// remaining completely unaware of whether they're talking to a service with database
/// access, an in-memory implementation, or a test mock.
///
/// **Design principles**:
/// - Operations are todo business-focused (create, update, etc.) not technical (save, find)
/// - Error handling uses transport layer errors (AppError) for consistency with handlers
/// - Async by default: All operations may involve I/O (database, external services)
/// - Immutable semantics: Operations return new state rather than modifying in place
///
/// **Usage pattern**:
/// Handlers receive `Arc<dyn TodoUsecase>` and call methods to perform todo business operations,
/// remaining completely unaware of whether they're talking to a service with database
/// access, an in-memory implementation, or a test mock.
#[async_trait]
pub trait TodoUsecase: Send + Sync {
    /// Creates a new todo item after validating business rules.
    ///
    /// Validates the request against todo domain constraints, persists the new todo,
    /// and returns the created entity with generated ID and timestamps.
    ///
    /// # Errors
    ///
    /// - `AppError::Validation` if the request violates todo business rules
    /// - `AppError::Internal` if persistence fails
    async fn create(&self, req: CreateTodoRequest) -> Result<Todo, AppError>;

    /// Retrieves a paginated list of todos using standardized pagination.
    ///
    /// Uses shared pagination parameters for consistent API behavior across
    /// all domains. Applies business rules for pagination limits and returns
    /// results with comprehensive metadata for client navigation.
    ///
    /// # Arguments
    ///
    /// * `params` - Standardized pagination parameters (page, per_page)
    ///
    /// # Returns
    ///
    /// Paginated result containing todos and metadata (total count, page info, etc.)
    ///
    /// # Errors
    ///
    /// - `AppError::Internal` if data access fails
    async fn list_paginated(&self, params: PaginationParams) -> Result<PaginatedResult<Todo>, AppError>;

    /// Retrieves a specific todo by its unique identifier.
    ///
    /// # Errors
    ///
    /// - `AppError::NotFound` if no todo exists with the given ID
    /// - `AppError::Internal` if data access fails
    async fn get(&self, id: Uuid) -> Result<Todo, AppError>;

    /// Updates an existing todo with partial or complete changes.
    ///
    /// Supports partial updates through optional fields in the request.
    /// Validates any provided changes against todo business rules before applying them.
    ///
    /// # Errors
    ///
    /// - `AppError::NotFound` if no todo exists with the given ID
    /// - `AppError::Validation` if the update violates todo business rules
    /// - `AppError::Internal` if persistence fails
    async fn update(
        &self,
        id: Uuid,
        req: UpdateTodoRequest,
    ) -> Result<Todo, AppError>;

    /// Removes a todo from the system permanently.
    ///
    /// # Errors
    ///
    /// - `AppError::NotFound` if no todo exists with the given ID
    /// - `AppError::Internal` if persistence fails
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
