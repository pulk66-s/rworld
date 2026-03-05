use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{delete, get, post},
    Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    DefaultActionPermission, DefaultServiceList, Permission, PermissionServiceTrait,
    UserPermissionService, PermissionStorage, PermissionAction, PermissionTarget,
};
use user::User;

type DefaultPermission = Permission<DefaultServiceList, DefaultActionPermission>;
type ServiceType = UserPermissionService<PermissionStorage<DefaultServiceList, DefaultActionPermission>, DefaultServiceList, DefaultActionPermission>;

#[derive(Debug, Deserialize)]
struct CreatePermissionRequest {
    user_id: u32,
    target: String,
    action: String,
}

#[derive(Debug, Deserialize)]
struct BatchPermissionsRequest {
    permissions: Vec<CreatePermissionRequest>,
}

#[derive(Debug, Serialize)]
struct PermissionResponse {
    user_id: i64,
    user_name: String,
    user_email: String,
    target: String,
    action: String,
}

impl From<DefaultPermission> for PermissionResponse {
    fn from(perm: DefaultPermission) -> Self {
        Self {
            user_id: perm.user().id,
            user_name: perm.user().name.clone(),
            user_email: perm.user().email.clone(),
            target: perm.target().as_str().to_string(),
            action: perm.action().as_str().to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
struct CheckPermissionResponse {
    has_permission: bool,
    user_id: u32,
    target: String,
    action: String,
}

pub struct PermissionGateway {
    service: ServiceType,
}

impl PermissionGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/permissions", post(create_permission))
            .route("/permissions/batch", post(create_batch_permissions))
            .route("/permissions/user/{user_id}", get(get_user_permissions))
            .route("/permissions/user/{user_id}", delete(delete_user_permission))
            .route(
                "/permissions/check/{user_id}/{target}/{action}",
                get(check_permission),
            )
            .with_state(self.service)
    }
}

async fn create_permission(
    State(service): State<ServiceType>,
    Json(req): Json<CreatePermissionRequest>,
) -> impl IntoResponse {
    let target = match DefaultServiceList::from_str(&req.target) {
        Ok(t) => t,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
    };

    let action = match DefaultActionPermission::from_str(&req.action) {
        Ok(a) => a,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
    };

    // Create a dummy user object - in real scenario, you'd fetch from database
    let user = User {
        id: req.user_id as i64,
        name: String::new(),
        email: String::new(),
        hashed_password: String::new(),
    };

    let permission = Permission::new(user, target, action);

    match service.create_permission(permission).await {
        Ok(perm) => {
            let response: PermissionResponse = perm.into();
            (StatusCode::CREATED, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn create_batch_permissions(
    State(service): State<ServiceType>,
    Json(req): Json<BatchPermissionsRequest>,
) -> impl IntoResponse {
    let mut permissions = Vec::new();

    for perm_req in req.permissions {
        let target = match DefaultServiceList::from_str(&perm_req.target) {
            Ok(t) => t,
            Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
        };

        let action = match DefaultActionPermission::from_str(&perm_req.action) {
            Ok(a) => a,
            Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
        };

        let user = User {
            id: perm_req.user_id as i64,
            name: String::new(),
            email: String::new(),
            hashed_password: String::new(),
        };

        permissions.push(Permission::new(user, target, action));
    }

    match service.create_many_permissions(permissions).await {
        Ok(perms) => {
            let responses: Vec<PermissionResponse> = perms.into_iter().map(Into::into).collect();
            (StatusCode::CREATED, Json(serde_json::json!(responses)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn get_user_permissions(
    State(service): State<ServiceType>,
    Path(user_id): Path<u32>,
) -> impl IntoResponse {
    match service.get_by_user_id(user_id).await {
        Ok(Some(perm)) => {
            let response: PermissionResponse = perm.into();
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Permission not found" })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn delete_user_permission(
    State(service): State<ServiceType>,
    Path(user_id): Path<u32>,
) -> impl IntoResponse {
    match service.delete_by_user_id(user_id).await {
        Ok(perm) => {
            let response: PermissionResponse = perm.into();
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn check_permission(
    State(service): State<ServiceType>,
    Path((user_id, target_str, action_str)): Path<(u32, String, String)>,
) -> impl IntoResponse {
    let target = match DefaultServiceList::from_str(&target_str) {
        Ok(t) => t,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
    };

    let action = match DefaultActionPermission::from_str(&action_str) {
        Ok(a) => a,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
    };

    match service.get_by_user_id(user_id).await {
        Ok(Some(perm)) => {
            let has_permission = perm.target().as_str() == target.as_str()
                && perm.action().as_str() == action.as_str();
            
            let response = CheckPermissionResponse {
                has_permission,
                user_id,
                target: target_str,
                action: action_str,
            };
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Ok(None) => {
            let response = CheckPermissionResponse {
                has_permission: false,
                user_id,
                target: target_str,
                action: action_str,
            };
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}
