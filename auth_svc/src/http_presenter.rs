use axum::{Json, Router, extract::State, routing::post};
use common::{HttpPresenter, HttpResult, map_service_error};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{AuthServiceTrait, LoginPayload, RegisterPayload};
use user::User;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum AuthResponse {
    Success {
        user: Option<User>,
        authenticated: bool,
    },
    Error {
        message: String,
    },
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
            Ok(user) => Self::Success {
                user: Some(user),
                authenticated: false,
            },
            Err(message) => Self::Error { message },
        })
    }
}

#[derive(Clone)]
pub struct AuthHttpPresenter<S: AuthServiceTrait> {
    service: Arc<S>,
}

impl<AuthService> AuthHttpPresenter<AuthService>
where
    AuthService: AuthServiceTrait + Send + Sync + Clone + 'static,
{
    pub fn new(service: AuthService) -> Self {
        Self {
            service: Arc::new(service),
        }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/auth/login", post(Self::login))
            .route("/auth/register", post(Self::register))
            .with_state(self)
    }

    async fn login(
        State(gateway): State<Self>,
        Json(payload): Json<LoginPayload>,
    ) -> HttpResult<AuthResponse> {
        let result = gateway
            .service
            .login(&payload.email, &payload.password)
            .await;
        let response = AuthResponse::from_login_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn register(
        State(gateway): State<Self>,
        Json(payload): Json<RegisterPayload>,
    ) -> HttpResult<AuthResponse> {
        let result = gateway
            .service
            .register(&payload.name, &payload.email, &payload.password)
            .await;
        let response = AuthResponse::from_register_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }
}

impl<S> HttpPresenter for AuthHttpPresenter<S>
where
    S: AuthServiceTrait + Send + Sync + Clone + 'static,
{
    fn router(self: Arc<Self>) -> Router {
        self.as_ref().clone().routes()
    }
}
