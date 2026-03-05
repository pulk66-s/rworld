mod healthcheck;
mod http_server;
mod minio_service;
mod minio_gateway;

use auction_svc::{AuctionGateway, AuctionService, PostgresAuctionStorage};
use minio_service::MinioService;
use minio_gateway::MinioGateway;
use trading_svc::{TradeGateway, TradeService, PostgresTradeStorage};
use wishlist_svc::{WishlistGateway, WishlistService, PostgresWishlistStorage};
use album_svc::{AlbumGateway, AlbumService, PostgresAlbumStorage};
use auth::{AuthService, AuthServiceTrait};
use card::{CardGateway, CardStorage};
use card_instance::{CardInstanceGateway, CardInstanceService, CardInstanceStorage};
use card_instance_inventory::CardInventoryStorage;
use common::SQLConnector;
use http_server::UnifiedHttpServer;
use std::env;
use user::{UserService, UserServiceTrait, UserStorage};
use user_permission_svc::{
    DefaultActionPermission, DefaultServiceList, PermissionGateway, PermissionStorage,
    UserPermissionService,
};

async fn ensure_default_admin<U, A>(user_service: &U, auth_service: &A) -> Result<(), String>
where
    U: UserServiceTrait,
    A: AuthServiceTrait,
{
    let admin_name = env::var("BORI_ADMIN_NAME").unwrap_or_else(|_| "admin".to_string());
    let admin_email =
        env::var("BORI_ADMIN_EMAIL").unwrap_or_else(|_| "admin@bori.local".to_string());
    let admin_password = env::var("BORI_ADMIN_PASSWORD").unwrap_or_else(|_| "admin".to_string());

    let existing_admin = user_service.get_user_by_email(&admin_email).await?;
    if existing_admin.is_some() {
        return Ok(());
    }

    auth_service
        .register(&admin_name, &admin_email, &admin_password)
        .await?;

    println!("Default admin user created: {}", admin_email);

    Ok(())
}

async fn migrate_cards_table(db: &SQLConnector) -> Result<(), String> {
    // Add missing columns to cards table if they don't exist
    sqlx::query("ALTER TABLE cards ADD COLUMN IF NOT EXISTS description TEXT NOT NULL DEFAULT ''")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add description column: {}", e))?;

    sqlx::query("ALTER TABLE cards ADD COLUMN IF NOT EXISTS rarity TEXT NOT NULL DEFAULT 'common'")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add rarity column: {}", e))?;

    sqlx::query("ALTER TABLE cards ADD COLUMN IF NOT EXISTS image_url TEXT")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add image_url column: {}", e))?;

    println!("Cards table migration completed");
    Ok(())
}

async fn migrate_permissions_table(db: &SQLConnector) -> Result<(), String> {
    // Create permissions table if it doesn't exist
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS permissions (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL,
            service VARCHAR(50) NOT NULL,
            action VARCHAR(50) NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            CONSTRAINT fk_permissions_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
            CONSTRAINT unique_permission UNIQUE (user_id, service, action)
        )"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create permissions table: {}", e))?;

    // Create indexes
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_permissions_user ON permissions(user_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create permissions user index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_permissions_service ON permissions(service)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create permissions service index: {}", e))?;

    println!("Permissions table migration completed");
    Ok(())
}

async fn migrate_card_instances_table(db: &SQLConnector) -> Result<(), String> {
    // Add condition column to card_instances table if it doesn't exist
    sqlx::query("ALTER TABLE card_instances ADD COLUMN IF NOT EXISTS condition TEXT NOT NULL DEFAULT 'near_mint'")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add condition column: {}", e))?;

    // Add constraint if it doesn't exist (this will fail if it already exists, which is fine)
    let _ = sqlx::query(
        "ALTER TABLE card_instances ADD CONSTRAINT check_instance_condition 
         CHECK (condition IN ('damaged', 'played', 'lightly_played', 'excellent', 'near_mint', 'mint'))"
    )
    .execute(db.pool())
    .await;

    // Create index if it doesn't exist
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_card_instances_condition ON card_instances(condition)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create condition index: {}", e))?;

    println!("Card instances table migration completed");
    Ok(())
}

async fn migrate_albums_table(db: &SQLConnector) -> Result<(), String> {
    // Create albums table
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS albums (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            name VARCHAR(255) NOT NULL,
            description TEXT,
            max_slots INTEGER NOT NULL DEFAULT 20,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create albums table: {}", e))?;

    // Create album_cards table
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS album_cards (
            id BIGSERIAL PRIMARY KEY,
            album_id BIGINT NOT NULL REFERENCES albums(id) ON DELETE CASCADE,
            card_id INTEGER NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
            slot_position INTEGER NOT NULL,
            added_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            CONSTRAINT unique_album_slot UNIQUE(album_id, slot_position),
            CONSTRAINT unique_album_card UNIQUE(album_id, card_id)
        )"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create album_cards table: {}", e))?;

    // Create indexes
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_albums_user_id ON albums(user_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create albums user index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_albums_created_at ON albums(created_at DESC)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create albums created_at index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_album_cards_album_id ON album_cards(album_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create album_cards album index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_album_cards_card_id ON album_cards(card_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create album_cards card index: {}", e))?;

    // Create update timestamp function
    sqlx::query(
        "CREATE OR REPLACE FUNCTION update_album_timestamp()
         RETURNS TRIGGER AS $$
         BEGIN
             NEW.updated_at = NOW();
             RETURN NEW;
         END;
         $$ LANGUAGE plpgsql"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create update_album_timestamp function: {}", e))?;

    // Drop trigger if exists
    sqlx::query("DROP TRIGGER IF EXISTS album_updated_at_trigger ON albums")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to drop album trigger: {}", e))?;

    // Create trigger
    sqlx::query(
        "CREATE TRIGGER album_updated_at_trigger
             BEFORE UPDATE ON albums
             FOR EACH ROW
             EXECUTE FUNCTION update_album_timestamp()"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create album trigger: {}", e))?;

    println!("Albums table migration completed");
    Ok(())
}

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");
    
    // Run migrations
    migrate_cards_table(&db)
        .await
        .expect("Failed to migrate cards table");
    
    migrate_permissions_table(&db)
        .await
        .expect("Failed to migrate permissions table");
    
    migrate_card_instances_table(&db)
        .await
        .expect("Failed to migrate card instances table");
    
    migrate_albums_table(&db)
        .await
        .expect("Failed to migrate albums table");
    
    let card_inventory_storage = CardInventoryStorage::new(db.clone());
    let user_storage = UserStorage::new(db.clone());
    let user_service = UserService::new(user_storage.clone());
    let auth_service = AuthService::new(UserService::new(user_storage));
    
    // Initialize card service
    let card_storage = CardStorage::new(db.clone());
    let card_gateway = CardGateway::new(card_storage);
    
    // Initialize card instance service
    let card_instance_storage = CardInstanceStorage::new(db.clone());
    let card_instance_service = CardInstanceService::new(card_instance_storage);
    let card_instance_gateway = CardInstanceGateway::new(card_instance_service);
    
    // Initialize auction service
    let auction_storage = PostgresAuctionStorage::new(db.pool().clone());
    let auction_service = AuctionService::new(auction_storage);
    let auction_gateway = AuctionGateway::new(auction_service);
    
    // Initialize trading service
    let trade_storage = PostgresTradeStorage::new(db.pool().clone());
    let trade_service = TradeService::new(trade_storage);
    let trade_gateway = TradeGateway::new(trade_service);
    
    // Initialize wishlist service
    let wishlist_storage = PostgresWishlistStorage::new(db.pool().clone());
    let wishlist_service = WishlistService::new(wishlist_storage);
    let wishlist_gateway = WishlistGateway::new(wishlist_service);
    
    // Initialize album service
    let album_storage = PostgresAlbumStorage::new(db.pool().clone());
    let album_service = AlbumService::new(album_storage);
    let album_gateway = AlbumGateway::new(album_service);
    
    // Initialize permission service
    let permission_storage = PermissionStorage::<DefaultServiceList, DefaultActionPermission>::new(db.clone());
    let permission_service = UserPermissionService::new(permission_storage);
    let permission_gateway = PermissionGateway::new(permission_service);
    
    // Initialize MinIO service
    let minio_service = MinioService::new()
        .expect("Failed to initialize MinIO service");
    
    // Ensure MinIO bucket exists
    if let Err(e) = minio_service.ensure_bucket_exists().await {
        eprintln!("Warning: Could not verify MinIO bucket: {}", e);
    }
    
    let minio_gateway = MinioGateway::new(minio_service);

    // Ensure default admin exists (but don't panic if it already exists)
    if let Err(e) = ensure_default_admin(&user_service, &auth_service).await {
        eprintln!("Warning: Could not ensure default admin user: {}", e);
        eprintln!("This is likely because the admin user already exists, which is fine.");
    }

    UnifiedHttpServer::new(user_service, auth_service, card_inventory_storage, card_gateway, card_instance_gateway, auction_gateway, trade_gateway, wishlist_gateway, album_gateway, permission_gateway, minio_gateway)
        .start("127.0.0.1:8081".to_string())
        .await
        .expect("Failed to start HTTP server");
}
