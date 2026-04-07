/// Domain modules organized by business capability.
///
/// This module contains all business domains within the application, each
/// encapsulating their respective business logic, entities, and operations.
/// The domain-driven organization ensures high cohesion within domains and
/// loose coupling between them.
///
/// **Organization principles**:
/// - Each domain is self-contained with no cross-domain dependencies
/// - Domains communicate through shared utilities and infrastructure
/// - Business logic is co-located with related entities and operations
/// - Each domain follows consistent internal structure and patterns
///
/// **Current domains**:
/// - **Todo**: Task management and todo item operations
/// - **User**: User management and profile operations (example for scaling)
///
/// **Adding new domains**:
/// 1. Create new domain folder: `domains/domain_name/`
/// 2. Implement standard structure: entity, dto, error, repository, service, usecase, handler, routes
/// 3. Add domain module declaration here
/// 4. Wire domain dependencies in Application layer
/// 5. Add domain routes to main router
///
/// **Scalability**: This organization supports unlimited domain growth without
/// affecting existing domains or requiring changes to infrastructure components.

pub mod todo;
pub mod user;
