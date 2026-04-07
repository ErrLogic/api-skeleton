/// Infrastructure layer module containing external service dependencies and configuration.
///
/// This module encapsulates all infrastructure concerns including database connections,
/// external service clients, and configuration management. It provides a clear boundary
/// between the application's core business logic and external systems.
///
/// **Components**:
/// - **Configuration**: Environment-based settings with validation
/// - **Database**: PostgreSQL connection pooling and management
/// - **Future services**: Redis, S3, message queues, etc.
///
/// **Design principles**:
/// - Fail fast: All connections established at startup
/// - Resource sharing: Arc<T> wrappers for efficient sharing
/// - Testing support: Easy mocking at infrastructure boundaries
/// - Centralized management: All external dependencies in one place

pub mod config;
pub mod database;

pub use config::Config;
pub use database::Infra;
