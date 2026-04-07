use std::env;

/// Application configuration loaded from environment variables.
///
/// Serves as the single source of truth for all configuration across the application.
/// This layer sits at the foundation of the clean architecture, providing validated
/// settings that drive infrastructure initialization and application behavior.
///
/// Design principle: Fail fast on invalid configuration at startup rather than
/// discovering configuration errors during runtime operations.
#[derive(Debug, Clone)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub redis: RedisConfig,
}

/// Database connection and pool configuration.
///
/// Controls how the application connects to PostgreSQL, including connection
/// limits that affect performance and resource utilization.
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

/// HTTP server binding configuration.
///
/// Determines the network interface and port the application listens on.
/// Supports both development (localhost) and production (0.0.0.0) deployments.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

/// Redis connection configuration for caching and session storage.
///
/// Currently minimal but designed to be extended with additional Redis-specific
/// settings like connection timeouts, TLS configuration, and cluster support.
#[derive(Debug, Clone)]
pub struct RedisConfig {
    pub url: String,
    // Add more Redis config as needed
}

impl Config {
    /// Loads and validates configuration from environment variables.
    ///
    /// Provides production-ready defaults for development environments while
    /// ensuring all configuration is explicitly validated at application startup.
    /// Invalid configuration values cause immediate application failure rather
    /// than runtime errors.
    ///
    /// # Errors
    ///
    /// Returns `ConfigError` if environment variables contain invalid values
    /// (e.g., non-numeric port numbers, invalid connection counts).
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            database: DatabaseConfig {
                url: env::var("DATABASE_URL")
                    .unwrap_or_else(|_| "postgresql://postgres:alpine@localhost:5432/todo-api".to_string()),
                max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                    .unwrap_or_else(|_| "5".to_string())
                    .parse()
                    .map_err(|_| ConfigError::InvalidMaxConnections)?,
            },
            server: ServerConfig {
                host: env::var("SERVER_HOST")
                    .unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: env::var("SERVER_PORT")
                    .unwrap_or_else(|_| "3000".to_string())
                    .parse()
                    .map_err(|_| ConfigError::InvalidPort)?,
            },
            redis: RedisConfig {
                url: env::var("REDIS_URL")
                    .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            },
        })
    }
}

/// Configuration parsing and validation errors.
///
/// These errors occur at application startup when environment variables
/// contain invalid values. They prevent the application from starting
/// rather than causing runtime failures.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Invalid max connections value")]
    InvalidMaxConnections,

    #[error("Invalid port value")]
    InvalidPort,
}
