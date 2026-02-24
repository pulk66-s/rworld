use portfolio_svc::{create_router, AppState, PriceService};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "portfolio_svc=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Create price service
    let price_service = PriceService::new();
    let state = AppState::new(price_service);

    // Build router
    let app = create_router(state);

    // Server address
    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    tracing::info!("Portfolio service listening on http://{}", addr);
    tracing::info!("Available endpoints:");
    tracing::info!("  GET  /health");
    tracing::info!("  GET  /api/crypto/:symbol");
    tracing::info!("  GET  /api/stock/:symbol");
    tracing::info!("  GET  /api/price/:asset_type/:symbol");
    tracing::info!("  POST /api/crypto/batch");

    // Start server
    axum::serve(listener, app).await?;

    Ok(())
}
