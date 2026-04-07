use axum::extract::State;
use axum::response::Json;
use serde_json::{json, Value};
use sqlx::Row;


/// System health check endpoint for infrastructure monitoring and observability.
///
/// This handler demonstrates legitimate direct access to the infrastructure layer
/// for cross-cutting concerns that don't belong in domain use cases. Health checks
/// are operational concerns, not business operations, so they bypass the normal
/// use case abstraction and interact directly with infrastructure dependencies.
///
/// **Architecture role**:
/// - Operational monitoring: Verifies external system connectivity and readiness
/// - Infrastructure access: Directly uses `state.infra` rather than domain use cases
/// - Service discovery: Provides health information for load balancers and orchestrators
/// - Failure detection: Enables automated alerting and recovery systems
///
/// **Design considerations**:
/// - Always returns 200 OK to prevent load balancer removal on partial failures
/// - Provides granular per-service health information for debugging
/// - Uses minimal database queries to avoid impacting application performance
/// - Extensible pattern for adding additional infrastructure health checks
///
/// **GET /health**
///
/// # Response Format
/// ```json
/// {
///   "status": "ok",
///   "services": {
///     "database": "healthy",
///     "redis": "healthy"
///   }
/// }
/// ```
///
/// Each service status can be:
/// - `"healthy"`: Service is operational and responding correctly
/// - `"unhealthy"`: Service is unavailable or returning errors
pub async fn health_check(State(state): State<crate::app::AppState>) -> Json<Value> {
    // Check database connectivity with minimal impact
    let db_status = match sqlx::query("SELECT 1 as health_check")
        .fetch_one(&*state.infra.db_pool)
        .await
    {
        Ok(row) => {
            let result: i32 = row.get::<i32, _>("health_check");
            if result == 1 {
                "healthy"
            } else {
                "unhealthy"
            }
        }
        Err(_) => "unhealthy",
    };

    // Future: Add Redis, S3, and other infrastructure health checks
    // let redis_status = check_redis_health(&state.infra.redis).await;

    Json(json!({
        "status": "ok",
        "services": {
            "database": db_status,
            // "redis": redis_status,
        }
    }))
}
