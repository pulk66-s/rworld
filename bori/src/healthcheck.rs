use axum::{
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
use serde_json::json;

/// Health check handler that returns service status
async fn health() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({
            "status": "healthy",
            "service": "bori",
            "timestamp": chrono::Utc::now().to_rfc3339()
        })),
    )
}

/// Readiness check handler
async fn ready() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({
            "status": "ready",
            "service": "bori"
        })),
    )
}

/// Returns the healthcheck routes
pub fn routes() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
}
