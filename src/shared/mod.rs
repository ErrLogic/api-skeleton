/// Shared utilities: errors, responses, pagination, validation, caching.
/// Domain-agnostic components with consistent behavior across the application.

pub mod cache;
pub mod error;
pub mod extractors;
pub mod health;
pub mod pagination;
pub mod response;
pub mod validation;

pub use cache::{Cache, CacheExt, RedisCache, user_cache_key, todo_cache_key, USER_CACHE_TTL, TODO_CACHE_TTL};
pub use error::{AppError, FromDomainError, FromRepositoryError};
pub use extractors::ApiJson;
pub use health::health_check;
pub use pagination::{PaginatedResult, PaginationParams};
pub use response::ApiResponse;
pub use validation::ValidationError;
