use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::{AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateUserRequest, UpdateUserRequest};
use super::entity::User;

/// Abstract interface for user-related business operations.
///
/// This trait defines the complete set of business operations available for
/// the user domain without coupling handlers to specific implementations.
/// It serves as the contract between the HTTP layer and user business logic,
/// enabling dependency inversion and supporting multiple implementations
/// (production services, test doubles, different business logic variants).
///
/// **Domain scope**: This usecase is specific to the user domain and defines
/// only user-related business operations. It has no knowledge of todos or
/// other domains beyond shared error types.
///
/// **Architecture role**:
/// - Abstraction barrier: Handlers depend on this trait, not concrete user services
/// - Business interface: Exposes user domain operations, not implementation details
/// - Testing seam: Allows easy mocking and stubbing for unit tests
/// - Implementation flexibility: Multiple implementations can satisfy this contract
///
/// **Design principles**:
/// - Operations are user business-focused (create, update, etc.) not technical (save, find)
/// - Error handling uses transport layer errors (AppError) for consistency with handlers
/// - Async by default: All operations may involve I/O (database, external services)
/// - Immutable semantics: Operations return new state rather than modifying in place
///
/// **Usage pattern**:
/// Handlers receive `Arc<dyn UserUsecase>` and call methods to perform user business operations,
/// remaining completely unaware of whether they're talking to a service with database
/// access, an in-memory implementation, or a test mock.
#[async_trait]
pub trait UserUsecase: Send + Sync {
    /// Creates a new user after validating business rules and checking for duplicates.
    ///
    /// Validates the request against user domain constraints, ensures email uniqueness,
    /// persists the new user, and returns the created entity with generated ID and timestamps.
    ///
    /// **Business logic**:
    /// - Validates name and email format
    /// - Normalizes email to lowercase for consistency
    /// - Prevents duplicate email addresses
    /// - Generates unique ID and timestamps
    ///
    /// # Errors
    ///
    /// - `AppError::Validation` if the request violates user business rules
    /// - `AppError::Validation` if email already exists (duplicate prevention)
    /// - `AppError::Internal` if persistence fails
    async fn create(&self, req: CreateUserRequest) -> Result<User, AppError>;

    /// Retrieves a specific user by their unique identifier.
    ///
    /// # Errors
    ///
    /// - `AppError::NotFound` if no user exists with the given ID
    /// - `AppError::Internal` if data access fails
    async fn get(&self, id: Uuid) -> Result<User, AppError>;

    /// Retrieves a list of users with standardized pagination.
    ///
    /// Uses shared pagination parameters for consistent API behavior across
    /// all domains. Results are ordered by creation time (newest first).
    ///
    /// # Arguments
    ///
    /// * `params` - Standardized pagination parameters (page, per_page)
    ///
    /// # Returns
    ///
    /// Paginated result containing users and metadata (total count, page info, etc.)
    ///
    /// # Errors
    ///
    /// - `AppError::Internal` if data access fails
    async fn list(&self, params: PaginationParams) -> Result<PaginatedResult<User>, AppError>;

    /// Updates an existing user with partial or complete changes.
    ///
    /// Supports partial updates through optional fields in the request.
    /// Validates any provided changes against user business rules before applying them.
    /// Prevents duplicate emails when updating email addresses.
    ///
    /// **Business logic**:
    /// - Validates any provided name/email changes
    /// - Normalizes email if being updated
    /// - Prevents email conflicts with other users
    /// - Updates timestamp automatically
    ///
    /// # Errors
    ///
    /// - `AppError::NotFound` if no user exists with the given ID
    /// - `AppError::Validation` if the update violates user business rules
    /// - `AppError::Validation` if email update conflicts with existing user
    /// - `AppError::Internal` if persistence fails
    async fn update(&self, id: Uuid, req: UpdateUserRequest) -> Result<User, AppError>;

    /// Removes a user from the system permanently.
    ///
    /// **Note**: In a production system, this might be implemented as a "soft delete"
    /// to preserve audit trails and handle foreign key relationships gracefully.
    ///
    /// # Errors
    ///
    /// - `AppError::NotFound` if no user exists with the given ID
    /// - `AppError::Internal` if persistence fails
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}

