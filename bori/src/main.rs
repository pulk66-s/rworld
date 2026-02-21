mod http_server;

use auth::{AuthService, AuthServiceTrait};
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

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");
    let card_inventory_storage = CardInventoryStorage::new(db.clone());
    let user_storage = UserStorage::new(db);
    let user_service = UserService::new(user_storage.clone());
    let auth_service = AuthService::new(UserService::new(user_storage));

    ensure_default_admin(&user_service, &auth_service)
        .await
        .expect("Failed to ensure default admin user");

    UnifiedHttpServer::new(user_service, auth_service, card_inventory_storage)
        .start("127.0.0.1:8081".to_string())
        .await
        .expect("Failed to start HTTP server");
}
