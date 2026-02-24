use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

use crate::handlers::{
    get_crypto_price, get_multiple_crypto_prices, get_price, get_stock_price, health_check,
    AppState,
};

/// Build the HTTP router with all API routes
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health check
        .route("/health", get(health_check))
        // Crypto endpoints
        .route("/api/crypto/:symbol", get(get_crypto_price))
        .route("/api/crypto/batch", post(get_multiple_crypto_prices))
        // Stock endpoints
        .route("/api/stock/:symbol", get(get_stock_price))
        // Generic price endpoint
        .route("/api/price/:asset_type/:symbol", get(get_price))
        // Add CORS layer
        .layer(CorsLayer::permissive())
        .with_state(state)
}
