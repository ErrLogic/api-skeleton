use axum::extract::State;
use axum::response::Json;
use redis::AsyncCommands;
use serde_json::{json, Value};
use sqlx::Row;


/// GET /health - System health check for database and Redis connectivity.
/// Returns 200 OK with per-service status for monitoring and load balancers.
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

    // Check Redis connectivity with minimal impact
    let redis_status = match state.infra.redis_client.get_multiplexed_async_connection().await {
        Ok(mut conn) => {
            // Test Redis with a simple operation
            match conn.set_ex::<_, _, ()>("health_check", "ok", 1).await {
                Ok(_) => "healthy",
                Err(_) => "unhealthy",
            }
        }
        Err(_) => "unhealthy",
    };

    Json(json!({
        "status": "ok",
        "services": {
            "database": db_status,
            "redis": redis_status,
        }
    }))
}
