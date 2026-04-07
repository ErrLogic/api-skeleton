use std::sync::Arc;

use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing::info;

use super::config::Config;

/// Infrastructure layer that manages external service dependencies.
///
/// This layer sits between configuration and business logic, handling the initialization
/// and lifecycle management of all external connections (databases, caches, message queues,
/// storage services, etc.). It serves as the boundary between the application's core logic
/// and the outside world.
///
/// Design principles:
/// - Fail fast: All infrastructure initialization happens at startup
/// - Resource sharing: Uses Arc<T> to safely share connections across the application
/// - Easy testing: Infrastructure can be mocked at this boundary for integration tests
/// - Centralized concerns: All external service configuration lives here, not scattered
///
/// When adding new infrastructure (Redis, S3, etc.), extend this struct and the
/// initialization logic in `new()`. The Application layer will then inject these
/// dependencies into repositories and services as needed.
#[derive(Clone)]
pub struct Infra {
    pub db_pool: Arc<PgPool>,
    pub redis_client: Arc<redis::Client>,
}

impl Infra {
    /// Initializes all infrastructure dependencies from validated configuration.
    ///
    /// This async constructor establishes connections to external services and
    /// validates connectivity before allowing the application to start serving requests.
    /// Any infrastructure failures here will prevent application startup rather than
    /// causing runtime errors.
    ///
    /// The initialization order may matter for some services (e.g., database migrations
    /// before Redis population), so dependencies are set up sequentially rather than
    /// in parallel.
    ///
    /// # Errors
    ///
    /// Returns `InfraError` if any external service connection fails, preventing
    /// the application from starting with broken infrastructure.
    pub async fn new(config: &Config) -> Result<Self, InfraError> {
        info!("Initializing infrastructure...");

        // Initialize database connection pool
        let db_pool = PgPoolOptions::new()
            .max_connections(config.database.max_connections)
            .connect(&config.database.url)
            .await
            .map_err(|e| InfraError::DatabaseConnection(e.to_string()))?;

        info!("Connected to PostgreSQL database");

        // Initialize Redis client
        let redis_client = redis::Client::open(config.redis.url.as_str())
            .map_err(|e| InfraError::RedisConnection(e.to_string()))?;

        // Test Redis connectivity using multiplexed connection (non-deprecated API)
        let mut conn = redis_client.get_multiplexed_async_connection().await
            .map_err(|e| InfraError::RedisConnection(e.to_string()))?;

        // Simple ping to verify Redis is working - explicit type to avoid fallback issues
        redis::cmd("PING").query_async::<()>(&mut conn).await
            .map_err(|e| InfraError::RedisConnection(format!("Redis ping failed: {}", e)))?;

        info!("Connected to Redis cache");

        Ok(Self {
            db_pool: Arc::new(db_pool),
            redis_client: Arc::new(redis_client),
        })
    }
}

/// Infrastructure initialization and connectivity errors.
///
/// These errors occur during application startup when external services are
/// unavailable or misconfigured. They represent infrastructure-layer failures
/// that prevent the application from functioning, distinct from business logic
/// errors that occur during request processing.
#[derive(Debug, thiserror::Error)]
pub enum InfraError {
    #[error("Database connection failed: {0}")]
    DatabaseConnection(String),

    #[error("Redis connection failed: {0}")]
    RedisConnection(String),
}
