use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::entity::Todo;

/// Errors returned by todo repository operations.
/// Internal: Database connection issues or SQL errors.
/// NotFound: Todo ID does not exist (only from get_by_id_strict).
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

/// CRUD operations for todo data in PostgreSQL.
/// All operations are async and may fail with database connectivity issues.
#[async_trait]
pub trait TodoRepository: Send + Sync {
    /// Creates a new todo with the given title.
    ///
    /// Generates UUID, sets completed=false, and timestamps automatically.
    /// Returns the complete todo entity with all generated fields.
    async fn create(&self, title: &str) -> Result<Todo, TodoRepositoryError>;

    /// Retrieves todos with pagination.
    ///
    /// Executes two queries: SELECT for data + COUNT(*) for total.
    /// Orders by created_at DESC (newest first).
    /// Returns (todos, total_count) for the entire table.
    async fn list_paginated(
        &self,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Todo>, i64), TodoRepositoryError>;

    /// Retrieves todo by ID, returns NotFound error if missing.
    ///
    /// Unlike optional methods, this explicitly returns TodoRepositoryError::NotFound
    /// rather than None for missing records.
    async fn get_by_id_strict(&self, id: Uuid) -> Result<Todo, TodoRepositoryError>;

    /// Updates todo fields. Only non-None parameters are updated.
    ///
    /// Uses COALESCE in SQL to preserve existing values for None fields.
    /// Always updates updated_at timestamp. Returns None if todo doesn't exist.
    async fn update(
        &self,
        id: Uuid,
        title: Option<&str>,
        completed: Option<bool>,
    ) -> Result<Option<Todo>, TodoRepositoryError>;

    /// Deletes todo by ID. Returns true if todo was found and deleted.
    ///
    /// Returns false if no todo exists with the given ID (not an error).
    async fn delete(&self, id: Uuid) -> Result<bool, TodoRepositoryError>;
}

/// Maps PostgreSQL todos table rows to Todo entities.
/// Private to maintain abstraction between database and domain layers.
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

/// PostgreSQL implementation of TodoRepository trait.
/// Uses connection pooling and converts sqlx errors to TodoRepositoryError.
pub struct PgTodoRepository {
    pool: PgPool,
}

impl PgTodoRepository {
    /// Creates repository instance with PostgreSQL connection pool.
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
