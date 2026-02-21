use common::TCPGateway;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{AuthServiceTrait, LoginPayload, RegisterPayload};
use user::User;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum AuthRequest {
    Login(LoginPayload),
    Register(RegisterPayload),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum AuthResponse {
    Success { user: Option<User>, authenticated: bool },
    Error { message: String },
}

impl AuthResponse {
    pub fn from_login_result(result: Result<User, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(user) => Self::Success {
                user: Some(user),
                authenticated: true,
            },
            Err(message) => Self::Error { message },
        })
    }

    pub fn from_register_result(result: Result<User, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(user) => Self::Success { user: Some(user), authenticated: false },
            Err(message) => Self::Error { message },
        })
    }
}

#[derive(Clone)]
pub struct AuthTcpGateway<S: AuthServiceTrait> {
    service: Arc<S>,
}

impl<S: AuthServiceTrait + Send + Sync + Clone + 'static> AuthTcpGateway<S> {
    pub fn new(service: S) -> Self {
        Self { service: Arc::new(service) }
    }

    pub async fn start(self, address: String) -> Result<(), String> {
        TCPGateway::new(address)
            .start(move |request: AuthRequest| {
                let gateway = self.clone();
                async move { gateway.handle_request(request).await }
            })
            .await
    }

    pub async fn handle_request(self, request: AuthRequest) -> Result<AuthResponse, String> {
        match request {
            AuthRequest::Login(payload) => {
                AuthResponse::from_login_result(self.service.login(&payload.email, &payload.password).await)
            }
            AuthRequest::Register(payload) => {
                AuthResponse::from_register_result(
                    self.service.register(&payload.name, &payload.email, &payload.password).await
                )
            }
        }
    }
}
