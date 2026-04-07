use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use crate::domain::Todo;

// ---------- repository-level errors ----------

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("repository error: {0}")]
    Internal(String),

    #[error("record not found")]
    NotFound,
}

impl From<sqlx::Error> for RepositoryError {
    fn from(e: sqlx::Error) -> Self {
        RepositoryError::Internal(e.to_string())
    }
}

// ---------- trait (abstract, database-agnostic) ----------

#[async_trait]
pub trait TodoRepository: Send + Sync {
    async fn create(&self, title: &str) -> Result<Todo, RepositoryError>;
    async fn list_paginated(
        &self,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<Todo>, i64), RepositoryError>;
    async fn get_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<Todo>, RepositoryError>;
    async fn update(
        &self,
        id: Uuid,
        title: Option<&str>,
        completed: Option<bool>,
    ) -> Result<Option<Todo>, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<bool, RepositoryError>;
}

// ---------- PostgreSQL implementation ----------

/// Internal DB row — maps directly to `todos` columns.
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

pub struct PgTodoRepository {
    pool: PgPool,
}

impl PgTodoRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TodoRepository for PgTodoRepository {
    async fn create(&self, title: &str) -> Result<Todo, RepositoryError> {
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
    ) -> Result<(Vec<Todo>, i64), RepositoryError> {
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

    async fn get_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<Todo>, RepositoryError> {
        let row: Option<TodoRow> =
            sqlx::query_as(r#"SELECT * FROM todos WHERE id = $1"#)
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        Ok(row.map(Todo::from))
    }

    async fn update(
        &self,
        id: Uuid,
        title: Option<&str>,
        completed: Option<bool>,
    ) -> Result<Option<Todo>, RepositoryError> {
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

    async fn delete(&self, id: Uuid) -> Result<bool, RepositoryError> {
        let result =
            sqlx::query(r#"DELETE FROM todos WHERE id = $1"#)
                .bind(id)
                .execute(&self.pool)
                .await?;

        Ok(result.rows_affected() > 0)
    }
}
