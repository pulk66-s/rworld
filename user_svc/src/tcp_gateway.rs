use common::TCPGateway;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::UserServiceTrait;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum UserRequest {
    GetById(u32),
    GetByName(String),
    GetByEmail(String),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum UserResponse {
    Success { user: Option<crate::User> },
    Error { message: String },
}

impl UserResponse {
    pub fn from_result(result: Result<Option<crate::User>, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(user) => Self::Success { user },
            Err(message) => Self::Error { message },
        })
    }
}

#[derive(Clone)]
pub struct UserTcpGateway<S: UserServiceTrait> {
    service: Arc<S>,
}

impl<UserService> UserTcpGateway<UserService>
where
    UserService: UserServiceTrait + Send + Sync + Clone + 'static,
{
    pub fn new(service: UserService) -> Self {
        Self {
            service: Arc::new(service),
        }
    }

    pub async fn start(self, address: String) -> Result<(), String> {
        TCPGateway::new(address)
            .start(move |request: UserRequest| {
                let gateway = self.clone();
                async move { gateway.handle_request(request).await }
            })
            .await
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
