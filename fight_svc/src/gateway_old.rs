use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    ActionType, CardInstanceId, Fight, FightId, FightRound, FightService, FightServiceTrait,
    FightStats, FightSummary, FightWithRounds, PostgresFightStorage, UserId,
};

type ServiceType = FightService<PostgresFightStorage>;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateFightRequest {
    pub player1_id: UserId,
    pub player2_id: UserId,
    pub player1_card_instance_id: CardInstanceId,
    pub player2_card_instance_id: CardInstanceId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StartFightRequest {
    pub user_id: UserId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PerformActionRequest {
    pub user_id: UserId,
    pub action_type: ActionType,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ForfeitRequest {
    pub user_id: UserId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FightQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 {
    20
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
}

#[derive(Clone)]
pub struct FightGateway {
    service: ServiceType,
}

impl FightGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/fights", post(create_fight))
            .route("/fights/active", get(get_active_fights))
            .route("/fights/:id", get(get_fight))
            .route("/fights/:id/details", get(get_fight_with_rounds))
            .route("/fights/:id/start", post(start_fight))
            .route("/fights/:id/action", post(perform_action))
            .route("/fights/:id/forfeit", post(forfeit_fight))
            .route("/users/:user_id/fights", get(get_user_fights))
            .route("/users/:user_id/stats", get(get_user_stats))
            .with_state(self.service)
    }
}

/// POST /fights - Create a new fight
async fn create_fight(
    State(service): State<ServiceType>,
    Json(req): Json<CreateFightRequest>,
) -> Json<ApiResponse<Fight>> {
    match service
        .create_fight(
            req.player1_id,
            req.player2_id,
            req.player1_card_instance_id,
            req.player2_card_instance_id,
        )
        .await
    {
        Ok(fight) => Json(ApiResponse::success(fight)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// GET /fights/:id - Get fight details
async fn get_fight(
    State(service): State<ServiceType>,
    Path(fight_id): Path<FightId>,
) -> Json<ApiResponse<Option<Fight>>> {
    match service.get_fight(fight_id).await {
        Ok(fight) => Json(ApiResponse::success(fight)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// GET /fights/:id/details - Get fight with all rounds
async fn get_fight_with_rounds(
    State(service): State<ServiceType>,
    Path(fight_id): Path<FightId>,
) -> Json<ApiResponse<Option<FightWithRounds>>> {
    match service.get_fight_with_rounds(fight_id).await {
        Ok(fight) => Json(ApiResponse::success(fight)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// POST /fights/:id/start - Start a pending fight
async fn start_fight(
    State(service): State<ServiceType>,
    Path(fight_id): Path<FightId>,
    Json(req): Json<StartFightRequest>,
) -> Json<ApiResponse<Fight>> {
    match service.start_fight(fight_id, req.user_id).await {
        Ok(fight) => Json(ApiResponse::success(fight)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// POST /fights/:id/action - Perform an action in a fight
async fn perform_action(
    State(service): State<ServiceType>,
    Path(fight_id): Path<FightId>,
    Json(req): Json<PerformActionRequest>,
) -> Json<ApiResponse<FightRound>> {
    match service
        .perform_action(fight_id, req.user_id, req.action_type)
        .await
    {
        Ok(round) => Json(ApiResponse::success(round)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// POST /fights/:id/forfeit - Forfeit a fight
async fn forfeit_fight(
    State(service): State<ServiceType>,
    Path(fight_id): Path<FightId>,
    Json(req): Json<ForfeitRequest>,
) -> Json<ApiResponse<Fight>> {
    match service.forfeit_fight(fight_id, req.user_id).await {
        Ok(fight) => Json(ApiResponse::success(fight)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// GET /users/:user_id/fights - Get fights for a user
async fn get_user_fights(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
    Query(query): Query<FightQuery>,
) -> Json<ApiResponse<Vec<FightSummary>>> {
    match service.get_user_fights(user_id, query.limit).await {
        Ok(fights) => Json(ApiResponse::success(fights)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// GET /fights/active - Get all active fights
async fn get_active_fights(
    State(service): State<ServiceType>,
    Query(query): Query<FightQuery>,
) -> Json<ApiResponse<Vec<FightSummary>>> {
    match service.get_active_fights(query.limit).await {
        Ok(fights) => Json(ApiResponse::success(fights)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}

/// GET /users/:user_id/stats - Get fight statistics for a user
async fn get_user_stats(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
) -> Json<ApiResponse<FightStats>> {
    match service.get_user_stats(user_id).await {
        Ok(stats) => Json(ApiResponse::success(stats)),
        Err(e) => Json(ApiResponse::error(e)),
    }
}
