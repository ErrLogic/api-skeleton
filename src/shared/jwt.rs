use serde::{Deserialize, Serialize};

/// JWT configuration loaded from environment variables.
/// Contains secrets and TTL settings for access and refresh tokens.
#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub access_ttl_seconds: i64,
    pub refresh_ttl_seconds: i64,
}

impl JwtConfig {
    /// Loads JWT configuration from environment variables.
    /// Returns error if required variables are missing.
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            secret: std::env::var("JWT_SECRET")?,
            access_ttl_seconds: std::env::var("JWT_ACCESS_TTL")
                .unwrap_or_else(|_| "3600".to_string()) // 1 hour default
                .parse()
                .unwrap_or(3600),
            refresh_ttl_seconds: std::env::var("JWT_REFRESH_TTL")
                .unwrap_or_else(|_| "2592000".to_string()) // 30 days default
                .parse()
                .unwrap_or(2592000),
        })
    }
}

/// JWT token claims structure.
/// Contains user identification and token metadata for security.
#[derive(Debug, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,        // user_id as string
    pub exp: i64,           // expiration timestamp
    pub jti: String,        // unique token ID for tracking
    pub token_type: String, // "access" or "refresh"
}
