use sqlx::postgres::PgPoolOptions;
use trading_svc::{PostgresTradeStorage, TradeService, TradeGateway};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load database URL from environment
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/trading_db".to_string());

    println!("🔗 Connecting to database...");
    
    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("✅ Database connected");

    // Initialize storage and service
    let storage = PostgresTradeStorage::new(pool);
    let service = TradeService::new(storage);
    let gateway = TradeGateway::new(service);

    // Create router
    let app = gateway.routes();

    // Start server
    let addr = "0.0.0.0:8085";
    println!("🚀 Trading service listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
