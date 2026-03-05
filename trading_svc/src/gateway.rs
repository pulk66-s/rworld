use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use common::HttpResult;
use serde::{Deserialize, Serialize};

use crate::{
    CardInstanceId, PostgresTradeStorage, Trade, TradeId, TradeService, TradeServiceTrait,
    TradeSummary, UserId,
};

type ServiceType = TradeService<PostgresTradeStorage>;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTradeRequest {
    pub initiator_id: UserId,
    pub recipient_id: UserId,
    pub initiator_cards: Vec<CardInstanceId>,
    pub recipient_cards: Vec<CardInstanceId>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApproveTradeRequest {
    pub user_id: UserId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CounterOfferRequest {
    pub user_id: UserId,
    pub initiator_cards: Vec<CardInstanceId>,
    pub recipient_cards: Vec<CardInstanceId>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RejectTradeRequest {
    pub user_id: UserId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CancelTradeRequest {
    pub user_id: UserId,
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
pub struct TradeGateway {
    service: ServiceType,
}

impl TradeGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/trades", post(create_trade))
            .route("/trades/{trade_id}", get(get_trade))
            .route("/trades/{trade_id}/approve", post(approve_trade))
            .route("/trades/{trade_id}/counter-offer", post(counter_offer))
            .route("/trades/{trade_id}/reject", post(reject_trade))
            .route("/trades/{trade_id}/cancel", post(cancel_trade))
            .route("/trades/{trade_id}/execute", post(execute_trade))
            .route("/users/{user_id}/trades", get(get_user_trades))
            .route("/users/{user_id}/trades/pending", get(get_pending_trades))
            .route("/users/{user_id}/trades/history", get(get_trade_history))
            .with_state(self.service)
    }
}

/// POST /trades - Create a new trade offer
async fn create_trade(
    State(service): State<ServiceType>,
    Json(req): Json<CreateTradeRequest>,
) -> HttpResult<ApiResponse<Trade>> {
    let result = service
        .create_trade(
            req.initiator_id,
            req.recipient_id,
            req.initiator_cards,
            req.recipient_cards,
            req.message,
        )
        .await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /trades/:trade_id - Get trade details
async fn get_trade(
    State(service): State<ServiceType>,
    Path(trade_id): Path<TradeId>,
) -> HttpResult<ApiResponse<Option<Trade>>> {
    // TODO: Extract user_id from authentication
    // For now, this endpoint is less secure - in production, add auth middleware
    let result = service.get_trade(trade_id, 0).await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// POST /trades/:trade_id/approve - Approve a trade
async fn approve_trade(
    State(service): State<ServiceType>,
    Path(trade_id): Path<TradeId>,
    Json(req): Json<ApproveTradeRequest>,
) -> HttpResult<ApiResponse<Trade>> {
    let result = service.approve_trade(trade_id, req.user_id).await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// POST /trades/:trade_id/counter-offer - Propose a counter-offer
async fn counter_offer(
    State(service): State<ServiceType>,
    Path(trade_id): Path<TradeId>,
    Json(req): Json<CounterOfferRequest>,
) -> HttpResult<ApiResponse<Trade>> {
    let result = service
        .counter_offer(
            trade_id,
            req.user_id,
            req.initiator_cards,
            req.recipient_cards,
            req.message,
        )
        .await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// POST /trades/:trade_id/reject - Reject a trade
async fn reject_trade(
    State(service): State<ServiceType>,
    Path(trade_id): Path<TradeId>,
    Json(req): Json<RejectTradeRequest>,
) -> HttpResult<ApiResponse<Trade>> {
    let result = service.reject_trade(trade_id, req.user_id).await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// POST /trades/:trade_id/cancel - Cancel a trade (initiator only)
async fn cancel_trade(
    State(service): State<ServiceType>,
    Path(trade_id): Path<TradeId>,
    Json(req): Json<CancelTradeRequest>,
) -> HttpResult<ApiResponse<Trade>> {
    let result = service.cancel_trade(trade_id, req.user_id).await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// POST /trades/:trade_id/execute - Execute an approved trade
async fn execute_trade(
    State(service): State<ServiceType>,
    Path(trade_id): Path<TradeId>,
) -> HttpResult<ApiResponse<Trade>> {
    let result = service.execute_trade(trade_id).await;

    match result {
        Ok(trade) => Ok(Json(ApiResponse::success(trade))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/trades - Get all trades for a user
async fn get_user_trades(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
) -> HttpResult<ApiResponse<Vec<Trade>>> {
    let result = service.get_user_trades(user_id).await;

    match result {
        Ok(trades) => Ok(Json(ApiResponse::success(trades))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/trades/pending - Get pending trades for a user
async fn get_pending_trades(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
) -> HttpResult<ApiResponse<Vec<Trade>>> {
    let result = service.get_pending_trades(user_id).await;

    match result {
        Ok(trades) => Ok(Json(ApiResponse::success(trades))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/trades/history - Get trade history for a user
async fn get_trade_history(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
) -> HttpResult<ApiResponse<Vec<TradeSummary>>> {
    let result = service.get_trade_history(user_id).await;

    match result {
        Ok(history) => Ok(Json(ApiResponse::success(history))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}
