mod healthcheck;
mod http_server;

use auction_svc::{AuctionGateway, AuctionService, PostgresAuctionStorage};
use trading_svc::{TradeGateway, TradeService, PostgresTradeStorage};
use wishlist_svc::{WishlistGateway, WishlistService, PostgresWishlistStorage};
use album_svc::{AlbumGateway, AlbumService, PostgresAlbumStorage};
use wallet_svc::{WalletGateway, WalletService, PostgresWalletStorage};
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

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");
    
    card::migration::migrate(&db)
        .await
        .expect("Failed to migrate cards table");
    
    user_permission_svc::migration::migrate(&db)
        .await
        .expect("Failed to migrate permissions table");
    
    card_instance::migration::migrate(&db)
        .await
        .expect("Failed to migrate card instances table");
    
    album_svc::migration::migrate(&db)
        .await
        .expect("Failed to migrate albums table");
    
    wallet_svc::migration::migrate(db.pool())
        .await
        .expect("Failed to migrate wallet tables");
    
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
    
    // Initialize wallet service
    let wallet_storage = PostgresWalletStorage::new(db.pool().clone());
    let wallet_service = WalletService::new(wallet_storage);
    let wallet_gateway = WalletGateway::new(wallet_service);

    // Ensure default admin exists (but don't panic if it already exists)
    if let Err(e) = ensure_default_admin(&user_service, &auth_service).await {
        eprintln!("Warning: Could not ensure default admin user: {}", e);
        eprintln!("This is likely because the admin user already exists, which is fine.");
    }

    UnifiedHttpServer::new(user_service, auth_service, card_inventory_storage, card_gateway, card_instance_gateway, auction_gateway, trade_gateway, wishlist_gateway, album_gateway, permission_gateway, wallet_gateway)
        .start("127.0.0.1:8081".to_string())
        .await
        .expect("Failed to start HTTP server");
}
