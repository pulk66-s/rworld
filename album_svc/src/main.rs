use album_svc::{AlbumService, PostgresAlbumStorage, AlbumGateway};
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

    // Create album service
    let album_storage = PostgresAlbumStorage::new(pool);
    let album_service = AlbumService::new(album_storage);
    let album_gateway = AlbumGateway::new(album_service);

    // Build the router
    let app = album_gateway.routes();

    // Start server
    let addr = "0.0.0.0:3031";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("Album Service listening on {}", addr);
    println!("  - Albums: /albums/:user_id");
    axum::serve(listener, app).await?;

    Ok(())
}
