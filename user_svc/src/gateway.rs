use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use common::{HttpPresenter, HttpResult, map_service_error};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{User, UserServiceTrait};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum UserRequest {
    GetById(u32),
    GetByName(String),
    GetByEmail(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserCreateRequest {
    pub name: String,
    pub email: String,
    pub hashed_password: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum UserResponse {
    Success { user: Option<User> },
    Error { message: String },
}

impl UserResponse {
    pub fn from_result(result: Result<Option<User>, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(user) => Self::Success { user },
            Err(message) => Self::Error { message },
        })
    }
}

#[derive(Clone)]
pub struct UserGateway<S: UserServiceTrait> {
    service: Arc<S>,
}

impl<UserService> UserGateway<UserService>
where
    UserService: UserServiceTrait + Send + Sync + Clone + 'static,
{
    pub fn new(service: UserService) -> Self {
        Self {
            service: Arc::new(service),
        }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/users/id/{id}", get(Self::get_by_id))
            .route("/users/name/{name}", get(Self::get_by_name))
            .route("/users/email/{email}", get(Self::get_by_email))
            .route("/users", post(Self::create_user))
            .with_state(self)
    }

    async fn get_by_id(State(gateway): State<Self>, Path(id): Path<u32>) -> HttpResult<UserResponse> {
        let result = gateway.service.get_user_by_id(id).await;
        let response = UserResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_by_name(State(gateway): State<Self>, Path(name): Path<String>) -> HttpResult<UserResponse> {
        let result = gateway.service.get_user_by_name(&name).await;
        let response = UserResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_by_email(
        State(gateway): State<Self>,
        Path(email): Path<String>,
    ) -> HttpResult<UserResponse> {
        let result = gateway.service.get_user_by_email(&email).await;
        let response = UserResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn create_user(
        State(gateway): State<Self>,
        Json(payload): Json<UserCreateRequest>,
    ) -> HttpResult<UserResponse> {
        let user = User::new(payload.name, payload.email, payload.hashed_password);
        let result = gateway.service.create_user(user).await.map(Some);
        let response = UserResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    pub async fn handle_request(self, request: UserRequest) -> Result<UserResponse, String> {
        match request {
            UserRequest::GetById(id) => UserResponse::from_result(self.service.get_user_by_id(id).await),
            UserRequest::GetByName(name) => {
                UserResponse::from_result(self.service.get_user_by_name(&name).await)
            }
            UserRequest::GetByEmail(email) => {
                UserResponse::from_result(self.service.get_user_by_email(&email).await)
            }
        }
    }
}

impl<UserService> HttpPresenter for UserGateway<UserService>
where
    UserService: UserServiceTrait + Send + Sync + Clone + 'static,
{
    fn router(self: Arc<Self>) -> Router {
        self.as_ref().clone().routes()
    }
}
