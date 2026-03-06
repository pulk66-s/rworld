mod gateway;

use auth::AuthService;
use common::SQLConnector;
use gateway::UnifiedGateway;
use item_instance_inventory_svc::ItemInventoryStorage;
use user::{UserService, UserStorage};
use wallet_svc::{WalletService, PostgresWalletStorage, WalletGateway};
use fight_svc::{FightService, PostgresFightStorage, FightGateway};

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");

    wallet_svc::migration::migrate(db.pool())
        .await
        .expect("Failed to migrate wallet tables");

    // Initialize fight service schema
    let fight_schema = include_str!("../../fight_svc/db/init.sql");
    sqlx::raw_sql(fight_schema).execute(db.pool()).await
        .expect("Failed to initialize fight schema");

    let item_inventory_storage = ItemInventoryStorage::new(db.clone());
    let storage = UserStorage::new(db.clone());
    let user_service = UserService::new(storage.clone());
    let auth_service = AuthService::new(UserService::new(storage));
    
    let wallet_storage = PostgresWalletStorage::new(db.pool().clone());
    let wallet_service = WalletService::new(wallet_storage);
    let wallet_gateway = WalletGateway::new(wallet_service);

    let fight_storage = PostgresFightStorage::new(db.pool().clone());
    let fight_service = FightService::new(fight_storage);
    let fight_gateway = FightGateway::new(fight_service);

    UnifiedGateway::new(user_service, auth_service, item_inventory_storage, wallet_gateway, fight_gateway)
        .start("127.0.0.1:8080".to_string())
        .await
        .expect("Failed to start gateway");
}
