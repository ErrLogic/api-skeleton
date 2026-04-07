/// Application layer module containing business logic composition and HTTP state management.
///
/// This module serves as the composition root for the application's business logic,
/// organizing domain services and providing the HTTP layer with access to business
/// operations. Unlike layer-based architectures, this app layer is organized around
/// domain boundaries and use case composition.
///
/// **Components**:
/// - **Application**: Business logic composition root that wires domain services
/// - **AppState**: HTTP layer state that provides handlers access to domain use cases
///
/// **Domain-driven benefits**:
/// - Each domain is wired independently in the Application layer
/// - AppState exposes domain use cases directly for handler convenience
/// - Adding new domains only requires extending this layer, not changing main.rs
/// - Clear separation between domain composition and HTTP state management
///
/// **Architecture role**:
/// - Bridges infrastructure dependencies with domain business logic
/// - Provides HTTP handlers with typed access to domain operations
/// - Maintains domain isolation while enabling cross-domain operations when needed
/// - Centralizes dependency injection for easier testing and configuration

pub mod application;
pub mod state;

pub use application::Application;
pub use state::AppState;
