use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::entity::User;

/// Infrastructure layer errors for user data access operations.
///
/// These errors represent failures at the user data persistence boundary,
/// distinct from user business logic errors. They capture infrastructure
/// concerns like database connectivity, constraint violations, and
/// system-level failures that prevent user data operations from completing.
///
/// **Domain scope**: While these are infrastructure errors, they are scoped
/// to user data operations. This allows for domain-specific error handling
/// and metrics while maintaining clear separation from business logic.
///
/// **Architecture role**:
/// - Infrastructure layer: Represents technical failures, not business rule violations
/// - Conversion boundary: Transformed into transport layer errors by user services
/// - System concerns: Database connectivity, constraint violations, timeouts
/// - Implementation-specific: May include database-specific error details for debugging
#[derive(Debug, Error)]
pub enum UserRepositoryError {
    #[error("user repository error: {0}")]
    Internal(String),

    #[error("user record not found")]
    NotFound,

    #[error("email already exists")]
    EmailConflict,
}

impl From<sqlx::Error> for UserRepositoryError {
    fn from(e: sqlx::Error) -> Self {
        // Check for unique constraint violations (email uniqueness)
        if let sqlx::Error::Database(db_err) = &e {
            if db_err.constraint().is_some() && db_err.constraint().unwrap().contains("email") {
                return UserRepositoryError::EmailConflict;
            }
        }

        UserRepositoryError::Internal(e.to_string())
    }
}

/// Abstract data access interface for user persistence operations.
///
/// This trait defines the user data persistence contract without coupling business
/// logic to specific database technologies or implementations. It serves as
/// the boundary between the user business logic and infrastructure layers,
/// enabling different storage strategies (PostgreSQL, MongoDB, in-memory, etc.)
/// while keeping user business logic database-agnostic.
///
/// **Domain scope**: This repository is specific to the user domain and handles
/// only user-related data operations. It has no knowledge of other domains.
///
/// **Architecture role**:
/// - Abstraction barrier: Isolates user business logic from persistence details
/// - Infrastructure interface: Defines what user storage operations are needed
/// - Implementation flexibility: Multiple storage backends can implement this trait
/// - Testing seam: Enables easy mocking for unit tests without database dependencies
///
/// **Design principles**:
/// - Operations mirror user business needs, not database schema structure
/// - Error handling focuses on what can go wrong, not how it goes wrong
/// - Return types match user domain model, not storage model (database rows)
/// - Methods support both successful operations and expected failure cases
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Persists a new user with the given name and email.
    ///
    /// Creates a new user record with generated ID and timestamps,
    /// returning the complete user domain entity. The email uniqueness
    /// constraint is enforced at the database level.
    ///
    /// # Errors
    ///
    /// - `UserRepositoryError::EmailConflict` if email already exists
    /// - `UserRepositoryError::Internal` for database connectivity or other constraint issues
    async fn create(&self, name: &str, email: &str) -> Result<User, UserRepositoryError>;

    /// Retrieves a user by their unique identifier.
    ///
    /// Returns `Some(user)` if found, `None` if no user exists with that ID.
    /// This distinguishes between "not found" (Ok(None)) and system errors.
    ///
    /// # Errors
    ///
    /// - `UserRepositoryError::Internal` for database connectivity issues
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, UserRepositoryError>;

    /// Retrieves a user by their email address.
    ///
    /// Returns `Some(user)` if found, `None` if no user exists with that email.
    /// Email comparison is case-insensitive as emails are stored normalized.
    ///
    /// # Errors
    ///
    /// - `UserRepositoryError::Internal` for database connectivity issues
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, UserRepositoryError>;

    /// Retrieves all users with optional pagination.
    ///
    /// Returns a list of users ordered by creation time (newest first).
    /// In a production system, this should always include pagination to
    /// prevent memory and performance issues with large datasets.
    ///
    /// # Errors
    ///
    /// - `UserRepositoryError::Internal` for database connectivity issues
    async fn list(&self, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<User>, UserRepositoryError>;

    /// Updates a user with partial field changes.
    ///
    /// Supports partial updates through optional parameters - only provided
    /// fields are updated. Returns the updated entity if found, None if
    /// no user exists with the given ID.
    ///
    /// # Errors
    ///
    /// - `UserRepositoryError::EmailConflict` if email change conflicts with existing user
    /// - `UserRepositoryError::Internal` for database connectivity or other constraint issues
    async fn update(
        &self,
        id: Uuid,
        name: Option<&str>,
        email: Option<&str>,
    ) -> Result<Option<User>, UserRepositoryError>;

    /// Retrieves a user by their unique identifier with explicit NotFound error.
    ///
    /// This method demonstrates explicit NotFound error usage versus Optional returns.
    /// It's used by services that need to distinguish between "not found" errors
    /// and successful empty results for logging and metrics purposes.
    async fn get_by_id_strict(&self, id: Uuid) -> Result<User, UserRepositoryError>;

    /// Removes a user from persistent storage.
    ///
    /// Returns `true` if a user was deleted, `false` if no user existed
    /// with the given ID. This allows callers to distinguish between
    /// successful deletion and "not found" cases.
    ///
    /// # Errors
    ///
    /// - `UserRepositoryError::Internal` for database connectivity issues
    async fn delete(&self, id: Uuid) -> Result<bool, UserRepositoryError>;
}

/// Internal database row representation for users table.
///
/// This struct maps directly to the PostgreSQL table structure and handles
/// the impedance mismatch between database types and user domain types.
/// It's kept private to maintain the abstraction boundary - external
/// code only sees user domain entities, never database rows.
#[derive(sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    name: String,
    email: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id: row.id,
            name: row.name,
            email: row.email,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// PostgreSQL-specific implementation of user data persistence.
///
/// Provides concrete user data access operations using PostgreSQL as the storage
/// backend. This implementation handles SQL query construction, parameter
/// binding, result mapping, and error conversion while maintaining the
/// abstraction defined by the UserRepository trait.
///
/// **Domain scope**: This implementation is specific to user data operations
/// and contains only user-related database queries and mappings.
///
/// **Design considerations**:
/// - Uses connection pooling for efficient resource management
/// - Handles partial updates with COALESCE for optional field updates
/// - Provides atomic operations with appropriate transaction boundaries
/// - Maps database errors to user repository-layer error types
/// - Returns user domain entities, not database-specific types
/// - Enforces email uniqueness through database constraints
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    /// Creates a new PostgreSQL user repository with the provided connection pool.
    ///
    /// Takes ownership of the pool to ensure proper connection management
    /// and resource cleanup throughout the repository's lifetime.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn create(&self, name: &str, email: &str) -> Result<User, UserRepositoryError> {
        let row: UserRow = sqlx::query_as(
            r#"
            INSERT INTO users (name, email)
            VALUES ($1, $2)
            RETURNING *
            "#,
        )
        .bind(name)
        .bind(email)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, UserRepositoryError> {
        let row: Option<UserRow> =
            sqlx::query_as(r#"SELECT * FROM users WHERE id = $1"#)
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        Ok(row.map(User::from))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, UserRepositoryError> {
        let row: Option<UserRow> =
            sqlx::query_as(r#"SELECT * FROM users WHERE email = $1"#)
                .bind(email.to_lowercase())
                .fetch_optional(&self.pool)
                .await?;

        Ok(row.map(User::from))
    }

    async fn list(&self, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<User>, UserRepositoryError> {
        let limit = limit.unwrap_or(50).min(100); // Cap at 100 for safety
        let offset = offset.unwrap_or(0);

        let rows: Vec<UserRow> = sqlx::query_as(
            r#"SELECT * FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2"#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(User::from).collect())
    }

    async fn update(
        &self,
        id: Uuid,
        name: Option<&str>,
        email: Option<&str>,
    ) -> Result<Option<User>, UserRepositoryError> {
        let row: Option<UserRow> = sqlx::query_as(
            r#"
            UPDATE users
            SET
                name         = COALESCE($1, name),
                email        = COALESCE($2, email),
                updated_at   = NOW()
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(name)
        .bind(email)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(User::from))
    }

    async fn get_by_id_strict(&self, id: Uuid) -> Result<User, UserRepositoryError> {
        let row: Option<UserRow> =
            sqlx::query_as(r#"SELECT * FROM users WHERE id = $1"#)
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        match row {
            Some(row) => Ok(row.into()),
            None => Err(UserRepositoryError::NotFound),
        }
    }

    async fn delete(&self, id: Uuid) -> Result<bool, UserRepositoryError> {
        let result =
            sqlx::query(r#"DELETE FROM users WHERE id = $1"#)
                .bind(id)
                .execute(&self.pool)
                .await?;

        Ok(result.rows_affected() > 0)
    }
}
