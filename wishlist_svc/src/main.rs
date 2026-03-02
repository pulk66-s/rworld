use sqlx::postgres::PgPoolOptions;
use wishlist_svc::{PostgresWishlistStorage, WishlistService, WishlistGateway};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load database URL from environment
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/wishlist_db".to_string());

    println!("🔗 Connecting to database...");
    
    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("✅ Database connected");

    // Initialize storage and service
    let storage = PostgresWishlistStorage::new(pool);
    let service = WishlistService::new(storage);
    let gateway = WishlistGateway::new(service);

    // Create router
    let app = gateway.routes();

    // Start server
    let addr = "0.0.0.0:8086";
    println!("🚀 Wishlist service listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
