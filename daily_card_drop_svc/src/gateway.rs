use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use common::{HttpResult, map_service_error};
use serde::{Deserialize, Serialize};

use crate::{Card, DailyDrop, DailyDropResponse, DailyDropService, DailyDropServiceTrait, PostgresDailyDropStorage};

type ServiceType = DailyDropService<PostgresDailyDropStorage>;

#[derive(Debug, Serialize, Deserialize)]
pub struct ClaimCardRequest {
    pub card_id: i32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ApiResponse<T> {
    Success { data: T },
    Error { message: String },
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self::Success { data }
    }

    pub fn error(message: String) -> Self {
        Self::Error { message }
    }

    pub fn from_result(result: Result<T, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(data) => Self::success(data),
            Err(message) => Self::error(message),
        })
    }
}

#[derive(Clone)]
pub struct DailyDropGateway {
    service: ServiceType,
}

impl DailyDropGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/daily-drop/:user_id", get(Self::get_todays_drop))
            .route("/daily-drop/:user_id/claim", post(Self::claim_card))
            .route("/daily-drop/:user_id/history", get(Self::get_drop_history))
            .with_state(self)
    }

    async fn get_todays_drop(
        State(gateway): State<Self>,
        Path(user_id): Path<i64>,
    ) -> HttpResult<ApiResponse<DailyDropResponse>> {
        let result = gateway.service.get_todays_drop(user_id).await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn claim_card(
        State(gateway): State<Self>,
        Path(user_id): Path<i64>,
        Json(payload): Json<ClaimCardRequest>,
    ) -> HttpResult<ApiResponse<Card>> {
        let result = gateway.service.claim_card(user_id, payload.card_id).await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_drop_history(
        State(gateway): State<Self>,
        Path(user_id): Path<i64>,
    ) -> HttpResult<ApiResponse<Vec<DailyDrop>>> {
        let result = gateway.service.get_drop_history(user_id).await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }
}
