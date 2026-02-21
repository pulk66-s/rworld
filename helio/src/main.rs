mod gateway;

use auth::AuthService;
use common::SQLConnector;
use gateway::UnifiedGateway;
use item_instance_inventory_svc::ItemInventoryStorage;
use user::{UserService, UserStorage};

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");

    let item_inventory_storage = ItemInventoryStorage::new(db.clone());
    let storage = UserStorage::new(db);
    let user_service = UserService::new(storage.clone());
    let auth_service = AuthService::new(UserService::new(storage));

    UnifiedGateway::new(user_service, auth_service, item_inventory_storage)
        .start("127.0.0.1:8080".to_string())
        .await
        .expect("Failed to start gateway");
}
