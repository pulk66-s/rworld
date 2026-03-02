mod http_server;

use auction_svc::{AuctionGateway, AuctionService, PostgresAuctionStorage};
use trading_svc::{TradeGateway, TradeService, PostgresTradeStorage};
use wishlist_svc::{WishlistGateway, WishlistService, PostgresWishlistStorage};
use auth::{AuthService, AuthServiceTrait};
use card::{CardGateway, CardStorage};
use card_instance_inventory::CardInventoryStorage;
use common::SQLConnector;
use http_server::UnifiedHttpServer;
use std::env;
use user::{UserService, UserServiceTrait, UserStorage};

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

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");
    
    // Run migrations
    migrate_cards_table(&db)
        .await
        .expect("Failed to migrate cards table");
    
    let card_inventory_storage = CardInventoryStorage::new(db.clone());
    let user_storage = UserStorage::new(db.clone());
    let user_service = UserService::new(user_storage.clone());
    let auth_service = AuthService::new(UserService::new(user_storage));
    
    // Initialize card service
    let card_storage = CardStorage::new(db.clone());
    let card_gateway = CardGateway::new(card_storage);
    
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

    ensure_default_admin(&user_service, &auth_service)
        .await
        .expect("Failed to ensure default admin user");

    UnifiedHttpServer::new(user_service, auth_service, card_inventory_storage, card_gateway, auction_gateway, trade_gateway, wishlist_gateway)
        .start("127.0.0.1:8081".to_string())
        .await
        .expect("Failed to start HTTP server");
}
