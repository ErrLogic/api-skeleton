use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::entity::User;

/// Errors returned by user repository operations.
/// Internal: Database connection issues or SQL errors.
/// NotFound: User ID does not exist (only from get_by_id_strict).
/// EmailConflict: Attempted to create/update with an email that already exists.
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

/// CRUD operations for user data in PostgreSQL.
/// All operations are async and may fail with database connectivity issues.
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Creates user with auto-generated UUID and timestamps. Returns EmailConflict if email exists.
    async fn create(&self, name: &str, email: &str) -> Result<User, UserRepositoryError>;

    /// Returns Some(User) if found, None if not found.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, UserRepositoryError>;

    /// Searches by lowercase email. Returns Some(User) if found, None if not found.
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, UserRepositoryError>;

    /// Returns users with default limit=50, max=100, ordered by created_at DESC.
    async fn list(&self, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<User>, UserRepositoryError>;

    /// Updates non-None fields using COALESCE, sets updated_at=NOW(). Returns None if user not found.
    async fn update(
        &self,
        id: Uuid,
        name: Option<&str>,
        email: Option<&str>,
    ) -> Result<Option<User>, UserRepositoryError>;

    /// Returns User or NotFound error (unlike find_by_id which returns None).
    async fn get_by_id_strict(&self, id: Uuid) -> Result<User, UserRepositoryError>;

    /// Returns true if user found and deleted, false if user didn't exist.
    async fn delete(&self, id: Uuid) -> Result<bool, UserRepositoryError>;
}

/// Maps PostgreSQL user table rows to User entities.
/// Private to maintain abstraction between database and domain layers.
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

/// PostgreSQL implementation of UserRepository trait.
/// Uses connection pooling and converts sqlx errors to UserRepositoryError.
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    /// Creates repository instance with PostgreSQL connection pool.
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
