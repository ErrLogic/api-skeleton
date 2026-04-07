/// Shared components used across multiple domains.
///
/// This module contains cross-cutting concerns and utilities that are used
/// by multiple domains within the application. These components are designed
/// to be domain-agnostic and provide consistent behavior across the entire
/// application.
///
/// **Components**:
/// - **Error handling**: Transport layer errors with resource context
/// - **Response formatting**: Standardized API response envelopes
/// - **Validation**: Client-side error reporting structures
/// - **Extractors**: HTTP request parsing with consistent error handling
/// - **Health checks**: Infrastructure monitoring endpoints
/// - **Pagination**: Standardized pagination across all domains
///
/// **Design principles**:
/// - Domain-agnostic: No dependencies on specific business logic
/// - Resource-aware: Support for multi-domain applications with resource context
/// - Consistency: Uniform behavior across all API endpoints
/// - Client-focused: Optimized for client application integration

pub mod error;
pub mod extractors;
pub mod health;
pub mod pagination;
pub mod response;
pub mod validation;

pub use error::{AppError, FromDomainError, FromRepositoryError};
pub use extractors::ApiJson;
pub use health::health_check;
pub use pagination::{PaginatedResult, PaginationParams};
pub use response::ApiResponse;
pub use validation::ValidationError;
