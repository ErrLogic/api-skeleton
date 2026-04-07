use async_trait::async_trait;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{info, warn};
use uuid::Uuid;

/// Cache TTL constants in seconds
pub const USER_CACHE_TTL: u64 = 3600; // 1 hour
pub const TODO_CACHE_TTL: u64 = 1800; // 30 minutes

/// Cache abstraction for storing and retrieving JSON-serialized data.
/// Works with JSON strings to ensure trait object compatibility.
#[async_trait]
pub trait Cache: Send + Sync {
    /// Retrieves JSON string from cache. Returns None if not found or on error.
    async fn get_json(&self, key: &str) -> Option<String>;

    /// Stores JSON string in cache with TTL in seconds. Logs errors but doesn't fail.
    async fn set_json(&self, key: &str, json: &str, ttl: u64);

    /// Removes value from cache. Ignores errors if key doesn't exist.
    async fn delete(&self, key: &str);
}

/// Extension trait for typed cache operations.
/// Provides convenient methods for serializable types.
pub trait CacheExt: Cache {
    /// Retrieves and deserializes value from cache.
    async fn get<T>(&self, key: &str) -> Option<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        let json = self.get_json(key).await?;
        match serde_json::from_str(&json) {
            Ok(value) => Some(value),
            Err(e) => {
                warn!("Failed to deserialize cached value for key {}: {}", key, e);
                None
            }
        }
    }

    /// Serializes and stores value in cache with TTL.
    async fn set<T>(&self, key: &str, value: &T, ttl: u64)
    where
        T: Serialize,
    {
        match serde_json::to_string(value) {
            Ok(json) => self.set_json(key, &json, ttl).await,
            Err(e) => {
                warn!("Failed to serialize value for cache key {}: {}", key, e);
            }
        }
    }
}

/// Blanket implementation for all Cache types
impl<T: ?Sized + Cache> CacheExt for T {}

/// Redis implementation of Cache trait.
/// Handles JSON serialization, connection pooling, and error logging.
pub struct RedisCache {
    client: Arc<redis::Client>,
}

impl RedisCache {
    /// Creates RedisCache with Redis client.
    pub fn new(client: Arc<redis::Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl Cache for RedisCache {
    async fn get_json(&self, key: &str) -> Option<String> {
        let mut conn = self.client.get_multiplexed_async_connection().await.ok()?;
        let cached_json: Option<String> = conn.get(key).await.ok()?;

        if cached_json.is_some() {
            info!("Cache hit for key: {}", key);
        }

        cached_json
    }

    async fn set_json(&self, key: &str, json: &str, ttl: u64) {
        if let Ok(mut conn) = self.client.get_multiplexed_async_connection().await {

            let result: Result<(), redis::RedisError> = conn.set_ex(key, json, ttl).await;
            if let Err(e) = result {
                warn!("Failed to cache value for key {}: {}", key, e);
            } else {
                info!("Cached value for key {} with TTL {}s", key, ttl);
            }
        }
    }

    async fn delete(&self, key: &str) {
        if let Ok(mut conn) = self.client.get_multiplexed_async_connection().await {
            let _: Result<i32, redis::RedisError> = conn.del(key).await;
        }
    }
}

/// Cache key helper functions for consistent key formatting

/// Returns cache key for user: "user:{id}"
pub fn user_cache_key(id: Uuid) -> String {
    format!("user:{}", id)
}

/// Returns cache key for todo: "todo:{id}"
pub fn todo_cache_key(id: Uuid) -> String {
    format!("todo:{}", id)
}
