use std::sync::Arc;

use crate::infra::Infra;

use super::application::Application;

/// HTTP layer application state that provides handlers access to business logic and infrastructure.
///
/// This is the bridge between Axum's HTTP handling and the application's domain-driven architecture.
/// It exposes both the business logic layer (Application with domain use cases) and infrastructure
/// layer (Infra) to HTTP handlers, allowing them to access domain operations and infrastructure
/// services for cross-cutting concerns like health checks.
///
/// **Domain-driven benefits**: Unlike the previous layer-based approach, this state provides
/// access to domain-specific use cases (todo_usecase, user_usecase, etc.) rather than generic
/// service abstractions, making the domain boundaries explicit at the HTTP layer.
///
/// **Architecture principles**:
/// - Layered access: `state.todo_usecase` for todo operations, `state.infra` for infrastructure
/// - Cheap cloning: Uses Arc<T> so Axum can efficiently pass state to multiple handlers
/// - Boundary enforcement: Handlers should primarily use domain use cases, only accessing
///   `state.infra` for infrastructure concerns (metrics, health checks, admin operations)
/// - Testing flexibility: Both application and infrastructure layers can be mocked independently
///
/// **Design rationale**:
/// Most HTTP handlers should only need `state.{domain}_usecase` to perform business operations.
/// Direct infrastructure access via `state.infra` is provided for cases where handlers
/// need to check system health, gather metrics, or perform administrative operations
/// that don't fit within specific domain use cases.
#[derive(Clone)]
pub struct AppState {
    /// Business logic layer containing all domain use cases.
    ///
    /// This provides the primary interface for handlers to access domain-specific
    /// business operations. Each domain exposes its operations through use case traits
    /// without coupling handlers to specific service implementations.
    pub todo_usecase: Arc<dyn crate::domains::todo::TodoUsecase + Send + Sync>,
    pub user_usecase: Arc<dyn crate::domains::user::UserUsecase + Send + Sync>,

    // Future domain use cases will be added here:
    // pub auth_usecase: Arc<dyn crate::domains::auth::AuthUsecase + Send + Sync>,

    /// Infrastructure layer containing external service connections.
    ///
    /// Primarily for health checks, metrics collection, and administrative
    /// operations. Most business logic handlers should not need direct
    /// infrastructure access.
    pub infra: Arc<Infra>,
}

impl AppState {
    /// Constructs application state from the composed business logic and infrastructure layers.
    ///
    /// Takes ownership of both layers and wraps them in Arc<T> for efficient sharing
    /// across multiple concurrent HTTP handlers. This is called once during application
    /// startup after all dependency injection has been completed.
    ///
    /// **Domain extraction**: Rather than exposing the entire Application layer,
    /// this extracts individual domain use cases for direct access by handlers,
    /// making domain boundaries explicit and improving ergonomics.
    pub fn new(application: Application, infra: Infra) -> Self {
        Self {
            // Extract domain use cases for direct handler access
            todo_usecase: application.todo_usecase.clone(),
            user_usecase: application.user_usecase.clone(),
            // auth_usecase: application.auth_usecase.clone(),

            infra: Arc::new(infra),
        }
    }
}
