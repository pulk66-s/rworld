use auction_svc::{AuctionGateway, AuctionService, PostgresAuctionStorage};
use sqlx::postgres::PgPoolOptions;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get database URL from environment
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost/helio".to_string());

    println!("Connecting to database...");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    println!("Database connected successfully");

    // Run migrations/initialize schema
    println!("Initializing database schema...");
    let schema = include_str!("../db/init.sql");
    sqlx::raw_sql(schema).execute(&pool).await?;
    println!("Schema initialized");

    // Create auction service
    let auction_storage = PostgresAuctionStorage::new(pool);
    let auction_service = AuctionService::new(auction_storage);
    let auction_gateway = AuctionGateway::new(auction_service);

    // Build the router
    let app = auction_gateway.routes();

    // Start server
    let addr = "0.0.0.0:3040";
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("Auction Service listening on {}", addr);
    println!("Endpoints:");
    println!("  POST   /auctions                  - Create auction");
    println!("  GET    /auctions                  - List active auctions");
    println!("  GET    /auctions/:id              - Get auction details");
    println!("  POST   /auctions/:id/bids         - Place bid");
    println!("  POST   /auctions/:id/cancel       - Cancel auction");
    println!("  GET    /auctions/seller/:id       - Get seller's auctions");
    println!("  GET    /auctions/bidder/:id       - Get auctions user bid on");
    println!("  POST   /auctions/process-expired  - Process expired auctions");

    axum::serve(listener, app).await?;

    Ok(())
}
