use std::sync::Arc;

use crate::domains::auth::{AuthService, AuthUsecase};
use crate::domains::todo::{PgTodoRepository, TodoService, TodoUsecase};
use crate::domains::user::{PgUserRepository, UserService, UserUsecase};
use crate::infra::Infra;
use crate::shared::{Cache, JwtConfig, RedisCache};

/// Wires domain repositories and services into use case traits.
/// Contains auth_usecase, todo_usecase and user_usecase for HTTP handlers.
#[derive(Clone)]
pub struct Application {
    pub auth_usecase: Arc<dyn AuthUsecase + Send + Sync>,
    pub todo_usecase: Arc<dyn TodoUsecase + Send + Sync>,
    pub user_usecase: Arc<dyn UserUsecase + Send + Sync>,
}

impl Application {
    /// Creates Application by wiring repositories and services from infrastructure.
    /// Pattern: repo -> service -> Arc<dyn Usecase> for each domain.
    pub fn new(infra: &Infra) -> Self {
        // Create shared cache
        let cache: Arc<dyn Cache + Send + Sync> = Arc::new(RedisCache::new(infra.redis_client.clone()));

        // Load JWT configuration
        let jwt_config = JwtConfig::from_env()
            .expect("JWT configuration must be loaded from environment");

        // Wire Auth domain
        let user_repository = Arc::new(PgUserRepository::new((*infra.db_pool).clone()));
        let auth_service = AuthService::new(user_repository.clone(), cache.clone(), jwt_config);
        let auth_usecase = Arc::new(auth_service) as Arc<dyn AuthUsecase + Send + Sync>;

        // Wire Todo domain
        let todo_repository = Arc::new(PgTodoRepository::new((*infra.db_pool).clone()));
        let todo_service = TodoService::new(todo_repository, cache.clone());
        let todo_usecase = Arc::new(todo_service) as Arc<dyn TodoUsecase + Send + Sync>;

        // Wire User domain
        let user_service = UserService::new(user_repository, cache.clone());
        let user_usecase = Arc::new(user_service) as Arc<dyn UserUsecase + Send + Sync>;

        Self {
            auth_usecase,
            todo_usecase,
            user_usecase,
        }
    }
}
