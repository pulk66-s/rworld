use crate::service::{CoinServiceTrait, WalletServiceError, WalletServiceTrait};
use crate::wallet::*;
use axum::{
    Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, delete, post, put},
    Json,
};
use serde::Deserialize;

type CoinServiceType = std::sync::Arc<dyn CoinServiceTrait>;
type WalletServiceType = std::sync::Arc<dyn WalletServiceTrait>;

#[derive(Clone)]
pub struct WalletGateway {
    coin_service: CoinServiceType,
    wallet_service: WalletServiceType,
}

impl WalletGateway {
    pub fn new<S>(service: S) -> Self 
    where 
        S: CoinServiceTrait + WalletServiceTrait + 'static
    {
        let arc_service = std::sync::Arc::new(service);
        Self {
            coin_service: arc_service.clone(),
            wallet_service: arc_service,
        }
    }

    pub fn routes(self) -> Router {
        Router::new()
            // Coin management
            .route("/coins", post(create_coin))
            .route("/coins", get(list_coins))
            .route("/coins/{coin_id}", get(get_coin))
            .route("/coins/{coin_id}", put(update_coin))
            .route("/coins/{coin_id}", delete(delete_coin))
            .route("/coins/{coin_id}/deactivate", post(deactivate_coin))
            .route("/coins/code/{code}", get(get_coin_by_code))
            // Wallet operations
            .route("/wallets", post(create_wallet))
            .route("/wallets/users/{user_id}", get(get_user_balances))
            .route("/wallets/users/{user_id}/coins/{coin_id}", get(get_wallet))
            .route("/wallets/add", post(add_coins))
            .route("/wallets/deduct", post(deduct_coins))
            .route("/wallets/transfer", post(transfer_coins))
            .route("/wallets/users/{user_id}/transactions", get(get_transaction_history))
            .with_state((self.coin_service, self.wallet_service))
    }
}

#[derive(Deserialize)]
struct CoinsQuery {
    #[serde(default)]
    include_inactive: bool,
}

#[derive(Deserialize)]
struct TransactionQuery {
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    offset: i64,
}

fn default_limit() -> i64 {
    50
}

// Coin Management Handlers
async fn create_coin(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Json(req): Json<CreateCoinRequest>,
) -> impl IntoResponse {
    let display_order = req.display_order.unwrap_or(0);
    match coin_service.create_coin(&req.code, &req.name, req.description.as_deref(), req.icon_url.as_deref(), display_order).await {
        Ok(coin) => (StatusCode::CREATED, Json(CoinResponse { coin })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn get_coin(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Path(coin_id): Path<CoinId>,
) -> impl IntoResponse {
    match coin_service.get_coin(coin_id).await {
        Ok(Some(coin)) => (StatusCode::OK, Json(CoinResponse { coin })).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "Coin not found" }))).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn get_coin_by_code(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Path(code): Path<String>,
) -> impl IntoResponse {
    match coin_service.get_coin_by_code(&code).await {
        Ok(Some(coin)) => (StatusCode::OK, Json(CoinResponse { coin })).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "Coin not found" }))).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn list_coins(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Query(query): Query<CoinsQuery>,
) -> impl IntoResponse {
    match coin_service.list_coins(query.include_inactive).await {
        Ok(coins) => (StatusCode::OK, Json(CoinsListResponse { coins })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn update_coin(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Path(coin_id): Path<CoinId>,
    Json(req): Json<UpdateCoinRequest>,
) -> impl IntoResponse {
    match coin_service.update_coin(
        coin_id,
        req.name.as_deref(),
        req.description.as_deref(),
        req.icon_url.as_deref(),
        req.is_active,
        req.display_order,
    ).await {
        Ok(coin) => (StatusCode::OK, Json(CoinResponse { coin })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn delete_coin(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Path(coin_id): Path<CoinId>,
) -> impl IntoResponse {
    match coin_service.delete_coin(coin_id).await {
        Ok(()) => (StatusCode::NO_CONTENT).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn deactivate_coin(
    State((coin_service, _)): State<(CoinServiceType, WalletServiceType)>,
    Path(coin_id): Path<CoinId>,
) -> impl IntoResponse {
    match coin_service.deactivate_coin(coin_id).await {
        Ok(coin) => (StatusCode::OK, Json(CoinResponse { coin })).into_response(),
        Err(e) => handle_error(e),
    }
}

// Wallet Operation Handlers
async fn create_wallet(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Json(req): Json<CreateWalletRequest>,
) -> impl IntoResponse {
    match wallet_service.create_wallet(req.user_id, req.coin_id).await {
        Ok(wallet) => (StatusCode::CREATED, Json(WalletResponse { wallet })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn get_wallet(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Path((user_id, coin_id)): Path<(UserId, CoinId)>,
) -> impl IntoResponse {
    match wallet_service.get_wallet(user_id, coin_id).await {
        Ok(Some(wallet)) => (StatusCode::OK, Json(WalletResponse { wallet })).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "Wallet not found" }))).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn get_user_balances(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Path(user_id): Path<UserId>,
) -> impl IntoResponse {
    match wallet_service.get_user_balances(user_id).await {
        Ok(balances) => (StatusCode::OK, Json(WalletBalancesResponse { user_id, balances })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn add_coins(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Json(req): Json<AddCoinsRequest>,
) -> impl IntoResponse {
    match wallet_service.add_coins(req.user_id, req.coin_id, req.amount, req.description).await {
        Ok((transaction, wallet)) => (StatusCode::OK, Json(TransactionResponse { transaction, wallet })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn deduct_coins(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Json(req): Json<DeductCoinsRequest>,
) -> impl IntoResponse {
    match wallet_service.deduct_coins(req.user_id, req.coin_id, req.amount, req.description).await {
        Ok((transaction, wallet)) => (StatusCode::OK, Json(TransactionResponse { transaction, wallet })).into_response(),
        Err(e) => handle_error(e),
    }
}

async fn transfer_coins(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Json(req): Json<TransferCoinsRequest>,
) -> impl IntoResponse {
    match wallet_service.transfer_coins(req.from_user_id, req.to_user_id, req.coin_id, req.amount, req.description).await {
        Ok((sender_tx, recipient_tx, sender_wallet, recipient_wallet)) => {
            (StatusCode::OK, Json(TransferResponse {
                sender_transaction: sender_tx,
                recipient_transaction: recipient_tx,
                sender_wallet,
                recipient_wallet,
            })).into_response()
        },
        Err(e) => handle_error(e),
    }
}

async fn get_transaction_history(
    State((_, wallet_service)): State<(CoinServiceType, WalletServiceType)>,
    Path(user_id): Path<UserId>,
    Query(query): Query<TransactionQuery>,
) -> impl IntoResponse {
    match wallet_service.get_transaction_history(user_id, query.limit, query.offset).await {
        Ok((transactions, total)) => {
            (StatusCode::OK, Json(TransactionHistoryResponse { user_id, transactions, total })).into_response()
        },
        Err(e) => handle_error(e),
    }
}

fn handle_error(error: WalletServiceError) -> axum::response::Response {
    let (status, message) = match error {
        WalletServiceError::InsufficientBalance => (StatusCode::BAD_REQUEST, "Insufficient balance"),
        WalletServiceError::InvalidAmount => (StatusCode::BAD_REQUEST, "Invalid amount"),
        WalletServiceError::SameUserTransfer => (StatusCode::BAD_REQUEST, "Cannot transfer to the same user"),
        WalletServiceError::WalletNotFound => (StatusCode::NOT_FOUND, "Wallet not found"),
        WalletServiceError::CoinNotFound => (StatusCode::NOT_FOUND, "Coin not found"),
        WalletServiceError::DuplicateCoinCode => (StatusCode::CONFLICT, "Coin code already exists"),
        WalletServiceError::StorageError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    };

    (status, Json(serde_json::json!({
        "error": message,
        "details": error.to_string()
    }))).into_response()
}
