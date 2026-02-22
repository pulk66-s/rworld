mod http_server;

use auth::{AuthService, AuthServiceTrait};
use card_instance_inventory::CardInventoryStorage;
use common::SQLConnector;
use http_server::UnifiedHttpServer;
use std::collections::HashSet;
use std::env;
use user::{UserService, UserServiceTrait, UserStorage};
use user_permission_svc::{
    Permission, PermissionServiceTrait, PermissionStorage, UserPermissionService, all_actions,
    all_services,
};

async fn ensure_super_admin<U, A, P>(
    user_service: &U,
    auth_service: &A,
    permission_service: &P,
) -> Result<(), String>
where
    U: UserServiceTrait,
    A: AuthServiceTrait,
    P: PermissionServiceTrait,
{
    let admin_name =
        env::var("BORI_SUPER_ADMIN_NAME").unwrap_or_else(|_| "super_admin".to_string());
    let admin_email =
        env::var("BORI_SUPER_ADMIN_EMAIL").unwrap_or_else(|_| "super-admin@bori.local".to_string());
    let admin_password =
        env::var("BORI_SUPER_ADMIN_PASSWORD").unwrap_or_else(|_| "super_admin".to_string());

    let admin_user = match user_service.get_user_by_email(&admin_email).await? {
        Some(user) => user,
        None => {
            auth_service
                .register(&admin_name, &admin_email, &admin_password)
                .await?
        }
    };

    let user_id = u32::try_from(admin_user.id)
        .map_err(|_| format!("Super admin id {} cannot fit into u32", admin_user.id))?;
    let existing_permissions = permission_service
        .get_many_by_user_ids(vec![user_id])
        .await?;
    let existing_keys: HashSet<(String, String)> = existing_permissions
        .into_iter()
        .map(|permission| {
            (
                permission.svc().as_str().to_string(),
                permission.action().as_str().to_string(),
            )
        })
        .collect();

    let mut missing_permissions = Vec::new();
    for svc in all_services() {
        for action in all_actions() {
            let key = (svc.as_str().to_string(), action.as_str().to_string());
            if !existing_keys.contains(&key) {
                missing_permissions.push(Permission::new(admin_user.clone(), svc.clone(), action));
            }
        }
    }

    if !missing_permissions.is_empty() {
        permission_service
            .create_many_permissions(missing_permissions)
            .await?;
    }

    println!("Super admin ensured with all rights: {}", admin_email);

    Ok(())
}

#[tokio::main]
async fn main() {
    let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
        .await
        .expect("Failed to connect to database");
    let permission_storage = PermissionStorage::new(db.clone());
    let permission_service = UserPermissionService::new(permission_storage);
    let card_inventory_storage = CardInventoryStorage::new(db.clone());
    let user_storage = UserStorage::new(db);
    let user_service = UserService::new(user_storage.clone());
    let auth_service = AuthService::new(UserService::new(user_storage));

    if let Err(e) = ensure_super_admin(&user_service, &auth_service, &permission_service).await {
        println!("{}", e);
    }

    UnifiedHttpServer::new(user_service, auth_service, card_inventory_storage)
        .start("127.0.0.1:8081".to_string())
        .await
        .expect("Failed to start HTTP server");
}
