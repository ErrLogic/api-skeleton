use std::sync::Arc;

use crate::domains::todo::{PgTodoRepository, TodoService, TodoUsecase};
use crate::domains::user::{PgUserRepository, UserService, UserUsecase};
use crate::infra::Infra;

/// Business logic composition layer that wires domain services into use case traits.
///
/// This layer serves as the application's composition root for business logic,
/// sitting between the infrastructure layer and the HTTP handlers. It's responsible
/// for constructing the complete object graph of repositories, services, and use cases
/// while maintaining the dependency inversion principle.
///
/// **Domain-driven organization**: Unlike the previous layer-based approach, this
/// Application layer wires dependencies on a per-domain basis, allowing each domain
/// to be independently configured and scaled.
///
/// **Architecture role**:
/// - Transforms infrastructure dependencies into domain-specific business logic components
/// - Exposes only use case traits to handlers, hiding concrete implementations
/// - Centralizes the composition of complex dependency graphs per domain
/// - Scales horizontally: new domains are added here without affecting main.rs
///
/// **Design principles**:
/// - Domain isolation: Each domain's dependencies are wired independently
/// - Use case traits are the public interface (what handlers depend on)
/// - Concrete services and repositories are implementation details (hidden)
/// - Dependencies flow inward: this layer depends on infrastructure, not vice versa
/// - Single responsibility: only composes objects, doesn't contain business logic
///
/// **Adding new domains**: Extend this struct with new use case trait fields and
/// wire the corresponding domain services in `new()`. The domain structure ensures
/// that adding users, auth, etc. doesn't interfere with existing todo logic.
#[derive(Clone)]
pub struct Application {
    pub todo_usecase: Arc<dyn TodoUsecase + Send + Sync>,
    pub user_usecase: Arc<dyn UserUsecase + Send + Sync>,

    // Future domains can be added here following the same pattern:
    // pub auth_usecase: Arc<dyn AuthUsecase + Send + Sync>,
}

impl Application {
    /// Composes all business logic components from infrastructure dependencies.
    ///
    /// This constructor builds the complete dependency graph for the application's
    /// business logic layer on a per-domain basis. It wires concrete repositories
    /// and services into use case trait objects that handlers can depend on without
    /// coupling to specific implementations.
    ///
    /// **Domain wiring pattern** for each domain:
    /// 1. Create domain repository with infrastructure dependencies (database pool, etc.)
    /// 2. Create domain service with repository dependency
    /// 3. Cast service to domain use case trait for loose coupling
    ///
    /// **Scalability**: This pattern ensures that adding new domains (user, auth, etc.)
    /// doesn't require changes to main.rs or existing domain logic—only this
    /// composition layer grows by adding new domain-specific wiring.
    pub fn new(infra: &Infra) -> Self {
        // Wire Todo domain
        let todo_repository = Arc::new(PgTodoRepository::new((*infra.db_pool).clone()));
        let todo_service = TodoService::new(todo_repository, infra.redis_client.clone());
        let todo_usecase = Arc::new(todo_service) as Arc<dyn TodoUsecase + Send + Sync>;

        // Wire User domain
        let user_repository = Arc::new(PgUserRepository::new((*infra.db_pool).clone()));
        let user_service = UserService::new(user_repository, infra.redis_client.clone());
        let user_usecase = Arc::new(user_service) as Arc<dyn UserUsecase + Send + Sync>;

        // Future: Wire other domains following the same pattern
        //
        // Wire Auth domain
        // let auth_repository = Arc::new(PgAuthRepository::new((*infra.db_pool).clone()));
        // let auth_service = AuthService::new(auth_repository, &user_repository);
        // let auth_usecase = Arc::new(auth_service) as Arc<dyn AuthUsecase + Send + Sync>;

        Self {
            todo_usecase,
            user_usecase,
            // auth_usecase,
        }
    }
}
