use daily_card_drop_svc::{
    DailyDropService,
    PostgresDailyDropStorage,
    DailyDropGateway,
};
use sqlx::postgres::PgPoolOptions;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get database URL from environment
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost/helio".to_string());

    println!("Connecting to database...");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("Database connected successfully");

    // Create daily drop service
    let drop_storage = PostgresDailyDropStorage::new(pool);
    let drop_service = DailyDropService::new(drop_storage);
    let drop_gateway = DailyDropGateway::new(drop_service);

    // Build the router
    let app = drop_gateway.routes();

    // Start server
    let addr = "0.0.0.0:3030";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("Daily Card Drop Service listening on {}", addr);
    println!("  - Daily Drops: /daily-drop/:user_id");
    axum::serve(listener, app).await?;

    Ok(())
}
