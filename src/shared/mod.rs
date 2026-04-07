/// Shared utilities: errors, responses, pagination, validation, caching, auth.
/// Domain-agnostic components with consistent behavior across the application.

pub mod auth_extractor;
pub mod cache;
pub mod error;
pub mod extractors;
pub mod health;
pub mod jwt;
pub mod pagination;
pub mod response;
pub mod validation;

pub use auth_extractor::AuthUser;
pub use cache::{todo_cache_key, user_cache_key, Cache, CacheExt, RedisCache, TODO_CACHE_TTL, USER_CACHE_TTL};
pub use error::{AppError, FromDomainError, FromRepositoryError};
pub use extractors::ApiJson;
pub use health::health_check;
pub use jwt::{JwtClaims, JwtConfig};
pub use pagination::{PaginatedResult, PaginationParams};
pub use response::ApiResponse;
pub use validation::ValidationError;
