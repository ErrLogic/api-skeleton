/// Shared pagination utilities for consistent pagination across all domains.
///
/// This module provides standardized pagination structures and logic that can be
/// used by any domain without duplication. It enforces consistent API contracts
/// and makes pagination behavior predictable for API consumers.
///
/// **Design decisions**:
/// - Uses `page` + `per_page` model (1-based page numbers, more intuitive for users)
/// - Provides sensible defaults (page=1, per_page=10)
/// - Enforces reasonable limits (max 100 items per page)
/// - Includes metadata for client-side navigation
///
/// **Usage pattern**:
/// ```rust
/// use crate::shared::pagination::{PaginationParams, PaginatedResult};
///
/// // In handlers
/// Query(params): Query<PaginationParams>
///
/// // In services
/// let result = PaginatedResult::new(data, total, &params);
/// ```

use serde::{Deserialize, Serialize};

/// Standard pagination query parameters used across all domains.
///
/// Provides consistent pagination interface for all list endpoints.
/// Uses 1-based page numbering which is more intuitive for end users
/// and common in web applications.
///
/// **Query parameters**:
/// - `page`: Page number (1-based, defaults to 1)
/// - `per_page`: Items per page (defaults to 10, capped at 100)
///
/// **Example usage**:
/// ```
/// GET /users?page=2&per_page=20
/// GET /todos?page=1&per_page=50
/// ```
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    /// Page number (1-based). Defaults to 1 if not provided.
    #[serde(default = "default_page")]
    pub page: i64,

    /// Number of items per page. Defaults to 10, maximum 100.
    #[serde(default = "default_per_page")]
    pub per_page: i64,
}

impl PaginationParams {
    /// Converts page-based parameters to offset-based for database queries.
    ///
    /// Applies business rules like maximum per_page limits and ensures
    /// page numbers are valid (>= 1).
    ///
    /// Returns (limit, offset) tuple for use in database queries.
    pub fn to_limit_offset(&self) -> (i64, i64) {
        let per_page = self.per_page.clamp(1, 100);
        let page = self.page.max(1);
        let offset = (page - 1) * per_page;
        (per_page, offset)
    }

    /// Gets the validated per_page value with applied limits.
    pub fn validated_per_page(&self) -> i64 {
        self.per_page.clamp(1, 100)
    }

    /// Gets the validated page number (ensures >= 1).
    pub fn validated_page(&self) -> i64 {
        self.page.max(1)
    }
}

/// Pagination metadata included in paginated responses.
///
/// Provides clients with all information needed to implement pagination
/// controls and display current position within the result set.
#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    /// Total number of items across all pages
    pub total: i64,

    /// Current page number (1-based)
    pub page: i64,

    /// Number of items per page
    pub per_page: i64,

    /// Total number of pages
    pub total_pages: i64,

    /// Whether there is a next page
    pub has_next: bool,

    /// Whether there is a previous page
    pub has_prev: bool,
}

impl PaginationMeta {
    /// Creates pagination metadata from total count and pagination parameters.
    pub fn new(total: i64, params: &PaginationParams) -> Self {
        let page = params.validated_page();
        let per_page = params.validated_per_page();
        let total_pages = if total == 0 { 1 } else { (total as f64 / per_page as f64).ceil() as i64 };

        Self {
            total,
            page,
            per_page,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }
}

/// Generic paginated result wrapper that can be used with any data type.
///
/// Provides consistent pagination response structure across all domains.
/// Contains both the requested data and pagination metadata.
///
/// **Type parameter**: T - The type of items being paginated
#[derive(Debug, Serialize)]
pub struct PaginatedResult<T> {
    /// The actual data items for this page
    pub data: Vec<T>,

    /// Pagination metadata (totals, page info, etc.)
    pub meta: PaginationMeta,
}

impl<T> PaginatedResult<T> {
    /// Creates a new paginated result from data and pagination information.
    ///
    /// # Arguments
    /// * `data` - The items for this page
    /// * `total` - Total number of items across all pages
    /// * `params` - The pagination parameters used for this request
    pub fn new(data: Vec<T>, total: i64, params: &PaginationParams) -> Self {
        let meta = PaginationMeta::new(total, params);
        Self { data, meta }
    }
}

fn default_page() -> i64 {
    1
}

fn default_per_page() -> i64 {
    10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_params_validation() {
        let params = PaginationParams { page: 0, per_page: 150 };
        let (limit, offset) = params.to_limit_offset();

        assert_eq!(params.validated_page(), 1); // Page 0 becomes 1
        assert_eq!(params.validated_per_page(), 100); // 150 clamped to 100
        assert_eq!(limit, 100);
        assert_eq!(offset, 0); // (1-1) * 100
    }

    #[test]
    fn test_pagination_meta() {
        let params = PaginationParams { page: 2, per_page: 10 };
        let meta = PaginationMeta::new(25, &params);

        assert_eq!(meta.total, 25);
        assert_eq!(meta.page, 2);
        assert_eq!(meta.per_page, 10);
        assert_eq!(meta.total_pages, 3); // ceil(25/10)
        assert_eq!(meta.has_next, true); // Page 2 of 3
        assert_eq!(meta.has_prev, true); // Page 2 > 1
    }
}
