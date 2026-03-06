use fight_svc::{FightGateway, FightService, PostgresFightStorage};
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

    // Create fight service
    let fight_storage = PostgresFightStorage::new(pool);
    let fight_service = FightService::new(fight_storage);
    let fight_gateway = FightGateway::new(fight_service);

    // Build the router
    let app = fight_gateway.routes();

    // Start server
    let addr = "0.0.0.0:3050";
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("Fight Service listening on {}", addr);
    println!("Endpoints:");
    println!("  POST   /fights                    - Create a new fight (multi-team)");
    println!("  GET    /fights/active             - Get all active fights");
    println!("  GET    /fights/:id                - Get fight state");
    println!("  GET    /fights/:id/details        - Get fight with all rounds");
    println!("  POST   /fights/:id/start          - Start a pending fight");
    println!("  POST   /fights/:id/action         - Perform an action (requires target)");
    println!("  POST   /fights/:id/forfeit        - Forfeit (entire team)");
    println!("  GET    /users/:user_id/fights     - Get user's fights");
    println!("  GET    /users/:user_id/stats      - Get user's fight stats");

    axum::serve(listener, app).await?;

    Ok(())
}
