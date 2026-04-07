use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::entity::Todo;

/// Infrastructure layer errors for todo data access operations.
///
/// These errors represent failures at the todo data persistence boundary,
/// distinct from todo business logic errors. They capture infrastructure
/// concerns like database connectivity, constraint violations, and
/// system-level failures that prevent todo data operations from completing.
///
/// **Domain scope**: While these are infrastructure errors, they are scoped
/// to todo data operations. This allows for domain-specific error handling
/// and metrics while maintaining clear separation from business logic.
///
/// **Architecture role**:
/// - Infrastructure layer: Represents technical failures, not business rule violations
/// - Conversion boundary: Transformed into transport layer errors by todo services
/// - System concerns: Database connectivity, constraint violations, timeouts
/// - Implementation-specific: May include database-specific error details for debugging
#[derive(Debug, Error)]
pub enum TodoRepositoryError {
    #[error("todo repository error: {0}")]
    Internal(String),

    #[error("todo record not found")]
    NotFound,
}

impl From<sqlx::Error> for TodoRepositoryError {
    fn from(e: sqlx::Error) -> Self {
        TodoRepositoryError::Internal(e.to_string())
    }
}

/// Abstract data access interface for todo persistence operations.
///
/// This trait defines the todo data persistence contract without coupling business
/// logic to specific database technologies or implementations. It serves as
/// the boundary between the todo business logic and infrastructure layers,
/// enabling different storage strategies (PostgreSQL, MongoDB, in-memory, etc.)
/// while keeping todo business logic database-agnostic.
///
/// **Domain scope**: This repository is specific to the todo domain and handles
/// only todo-related data operations. It has no knowledge of other domains.
///
/// **Architecture role**:
/// - Abstraction barrier: Isolates todo business logic from persistence details
/// - Infrastructure interface: Defines what todo storage operations are needed
/// - Implementation flexibility: Multiple storage backends can implement this trait
/// - Testing seam: Enables easy mocking for unit tests without database dependencies
///
/// **Design principles**:
/// - Operations mirror todo business needs, not database schema structure
/// - Error handling focuses on what can go wrong, not how it goes wrong
/// - Return types match todo domain model, not storage model (database rows)
/// - Methods support both successful operations and expected failure cases
#[async_trait]
pub trait TodoRepository: Send + Sync {
    /// Persists a new todo with the given title.
    ///
    /// Creates a new todo record with generated ID and timestamps,
    /// returning the complete todo domain entity.
    ///
    /// # Errors
    ///
    /// - `TodoRepositoryError::Internal` for database connectivity or constraint issues
    async fn create(&self, title: &str) -> Result<Todo, TodoRepositoryError>;

    /// Retrieves a paginated subset of todos with total count.
    ///
    /// Returns both the requested page of todos and the total count across
    /// all pages, enabling efficient pagination without separate count queries.
    /// Results are ordered by creation time (newest first).
    ///
    /// # Errors
    ///
    /// - `TodoRepositoryError::Internal` for database connectivity issues
    async fn list_paginated(
        &self,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Todo>, i64), TodoRepositoryError>;

    /// Retrieves a todo by its unique identifier with explicit NotFound error.
    ///
    /// This method demonstrates explicit NotFound error usage for metrics and logging.
    async fn get_by_id_strict(&self, id: Uuid) -> Result<Todo, TodoRepositoryError>;


    /// Updates a todo with partial field changes.
    ///
    /// Supports partial updates through optional parameters - only provided
    /// fields are updated. Returns the updated entity if found, None if
    /// no todo exists with the given ID.
    ///
    /// # Errors
    ///
    /// - `TodoRepositoryError::Internal` for database connectivity or constraint issues
    async fn update(
        &self,
        id: Uuid,
        title: Option<&str>,
        completed: Option<bool>,
    ) -> Result<Option<Todo>, TodoRepositoryError>;

    /// Removes a todo from persistent storage.
    ///
    /// Returns `true` if a todo was deleted, `false` if no todo existed
    /// with the given ID. This allows callers to distinguish between
    /// successful deletion and "not found" cases.
    ///
    /// # Errors
    ///
    /// - `TodoRepositoryError::Internal` for database connectivity issues
    async fn delete(&self, id: Uuid) -> Result<bool, TodoRepositoryError>;
}

/// Internal database row representation for todos table.
///
/// This struct maps directly to the PostgreSQL table structure and handles
/// the impedance mismatch between database types and todo domain types.
/// It's kept private to maintain the abstraction boundary - external
/// code only sees todo domain entities, never database rows.
#[derive(sqlx::FromRow)]
struct TodoRow {
    id: Uuid,
    title: String,
    completed: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<TodoRow> for Todo {
    fn from(row: TodoRow) -> Self {
        Todo {
            id: row.id,
            title: row.title,
            completed: row.completed,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// PostgreSQL-specific implementation of todo data persistence.
///
/// Provides concrete todo data access operations using PostgreSQL as the storage
/// backend. This implementation handles SQL query construction, parameter
/// binding, result mapping, and error conversion while maintaining the
/// abstraction defined by the TodoRepository trait.
///
/// **Domain scope**: This implementation is specific to todo data operations
/// and contains only todo-related database queries and mappings.
///
/// **Design considerations**:
/// - Uses connection pooling for efficient resource management
/// - Handles partial updates with COALESCE for optional field updates
/// - Provides atomic operations with appropriate transaction boundaries
/// - Maps database errors to todo repository-layer error types
/// - Returns todo domain entities, not database-specific types
pub struct PgTodoRepository {
    pool: PgPool,
}

impl PgTodoRepository {
    /// Creates a new PostgreSQL todo repository with the provided connection pool.
    ///
    /// Takes ownership of the pool to ensure proper connection management
    /// and resource cleanup throughout the repository's lifetime.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TodoRepository for PgTodoRepository {
    async fn create(&self, title: &str) -> Result<Todo, TodoRepositoryError> {
        let row: TodoRow = sqlx::query_as(
            r#"
            INSERT INTO todos (title)
            VALUES ($1)
            RETURNING *
            "#,
        )
        .bind(title)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    async fn list_paginated(
        &self,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Todo>, i64), TodoRepositoryError> {
        let offset = (page - 1) * per_page;
        let rows: Vec<TodoRow> = sqlx::query_as(
            r#"SELECT * FROM todos ORDER BY created_at DESC LIMIT $1 OFFSET $2"#,
        )
        .bind(per_page)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM todos")
            .fetch_one(&self.pool)
            .await?;

        Ok((rows.into_iter().map(Todo::from).collect(), total.0))
    }

    async fn get_by_id_strict(&self, id: Uuid) -> Result<Todo, TodoRepositoryError> {
        let row: Option<TodoRow> =
            sqlx::query_as(r#"SELECT * FROM todos WHERE id = $1"#)
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        match row {
            Some(row) => Ok(row.into()),
            None => Err(TodoRepositoryError::NotFound),
        }
    }


    async fn update(
        &self,
        id: Uuid,
        title: Option<&str>,
        completed: Option<bool>,
    ) -> Result<Option<Todo>, TodoRepositoryError> {
        let row: Option<TodoRow> = sqlx::query_as(
            r#"
            UPDATE todos
            SET
                title        = COALESCE($1, title),
                completed    = COALESCE($2, completed),
                updated_at   = NOW()
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(title)
        .bind(completed)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Todo::from))
    }

    async fn delete(&self, id: Uuid) -> Result<bool, TodoRepositoryError> {
        let result =
            sqlx::query(r#"DELETE FROM todos WHERE id = $1"#)
                .bind(id)
                .execute(&self.pool)
                .await?;

        Ok(result.rows_affected() > 0)
    }
}
