use wallet_svc::{PostgresWalletStorage, WalletService, WalletGateway};
use sqlx::postgres::PgPoolOptions;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get database URL from environment
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost/helio".to_string());

    println!("🔗 Connecting to database...");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    println!("✅ Database connected successfully");

    // Run migrations/initialize schema (comment out after first run)
    // println!("📦 Initializing database schema...");
    // let schema = include_str!("../db/init.sql");
    // sqlx::raw_sql(schema).execute(&pool).await?;
    // println!("✅ Schema initialized");

    // Create wallet service
    let wallet_storage = PostgresWalletStorage::new(pool);
    let wallet_service = WalletService::new(wallet_storage);
    let wallet_gateway = WalletGateway::new(wallet_service);

    // Build the router
    let app = wallet_gateway.routes();

    // Start server
    let addr = "0.0.0.0:3060";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("🚀 Wallet Service listening on {}", addr);
    println!("\n📦 Coin Management:");
    println!("  - Create Coin: POST /coins");
    println!("  - List Coins: GET /coins");
    println!("  - Get Coin: GET /coins/:coin_id");
    println!("  - Get Coin by Code: GET /coins/code/:code");
    println!("  - Update Coin: PUT /coins/:coin_id");
    println!("  - Deactivate Coin: POST /coins/:coin_id/deactivate");
    println!("  - Delete Coin: DELETE /coins/:coin_id");
    println!("\n💰 Wallet Operations:");
    println!("  - Create Wallet: POST /wallets");
    println!("  - Get User Balances: GET /wallets/users/:user_id");
    println!("  - Get Wallet: GET /wallets/users/:user_id/coins/:coin_id");
    println!("  - Add Coins: POST /wallets/add");
    println!("  - Deduct Coins: POST /wallets/deduct");
    println!("  - Transfer Coins: POST /wallets/transfer");
    println!("  - Transaction History: GET /wallets/users/:user_id/transactions");
    
    axum::serve(listener, app).await?;

    Ok(())
}

