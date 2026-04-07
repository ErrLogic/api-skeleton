use axum::Router;
use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::app::AppState;
use crate::shared::health_check;

/// Constructs the complete HTTP router with all domain routes and shared endpoints.
///
/// This function serves as the HTTP layer's composition root, assembling all
/// domain route modules into a single router tree with consistent middleware application.
/// Unlike layer-based routing, this composes routes by domain boundaries while
/// maintaining shared cross-cutting concerns.
///
/// **Domain-driven organization**: Each business domain defines its own route module,
/// which this function composes into the complete API structure. This allows domains
/// to evolve independently while maintaining a cohesive API surface.
///
/// **Architecture role**:
/// - Route composition: Organizes domain route modules into a coherent API structure
/// - Middleware orchestration: Applies cross-cutting concerns (CORS, tracing, etc.)
/// - State binding: Connects HTTP layer to the application's domain use cases
/// - Transport boundary: Defines the complete HTTP interface for the application
///
/// **Design principles**:
/// - Domain routes: Each domain gets its own route module for maintainability
/// - Consistent middleware: Cross-cutting concerns applied uniformly across all routes
/// - Operational endpoints: System routes (health checks) separated from business routes
/// - Development-friendly: CORS and tracing configured for developer experience
///
/// **Scalability**: Adding new domains requires only importing the domain route module
/// and nesting it under the appropriate path. No changes to middleware or shared
/// infrastructure are needed.
pub fn app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // Domain-specific routes
        .nest("/todos", crate::domains::todo::routes::router())
        .nest("/users", crate::domains::user::routes::router())
        // Future domain routes would be added here:
        // .nest("/auth", crate::domains::auth::routes::router())

        // Shared operational endpoints
        .route("/health", get(health_check))

        // Apply middleware uniformly across all routes
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
