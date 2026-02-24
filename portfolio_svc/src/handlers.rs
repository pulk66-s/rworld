use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use std::sync::Arc;

use crate::dto::{
    ErrorResponse, GetMultiplePricesRequest, MultiplePricesResponse, PriceResponse,
};
use crate::{AssetType, PortfolioError, PriceService};

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub price_service: Arc<PriceService>,
}

impl AppState {
    pub fn new(price_service: PriceService) -> Self {
        Self {
            price_service: Arc::new(price_service),
        }
    }
}

/// Health check endpoint
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "portfolio_svc"
    }))
}

/// Get cryptocurrency price
/// GET /api/crypto/:symbol
pub async fn get_crypto_price(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<PriceResponse>, AppError> {
    let price_info = state.price_service.get_crypto_price(&symbol).await?;
    Ok(Json(PriceResponse::new(symbol, price_info)))
}

/// Get stock price
/// GET /api/stock/:symbol
pub async fn get_stock_price(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<PriceResponse>, AppError> {
    let price_info = state.price_service.get_stock_price(&symbol).await?;
    Ok(Json(PriceResponse::new(symbol, price_info)))
}

/// Get asset price by type
/// GET /api/price/:asset_type/:symbol
pub async fn get_price(
    State(state): State<AppState>,
    Path((asset_type, symbol)): Path<(String, String)>,
) -> Result<Json<PriceResponse>, AppError> {
    let asset_type = match asset_type.to_lowercase().as_str() {
        "crypto" => AssetType::Crypto,
        "stock" => AssetType::Stock,
        _ => return Err(AppError::BadRequest("Invalid asset type".to_string())),
    };

    let price_info = state.price_service.get_price(&symbol, asset_type).await?;
    Ok(Json(PriceResponse::new(symbol, price_info)))
}

/// Get multiple crypto prices
/// POST /api/crypto/batch
pub async fn get_multiple_crypto_prices(
    State(state): State<AppState>,
    Json(request): Json<GetMultiplePricesRequest>,
) -> Result<Json<MultiplePricesResponse>, AppError> {
    let prices = state
        .price_service
        .get_multiple_crypto_prices(&request.symbols)
        .await?;

    let price_responses: Vec<PriceResponse> = prices
        .into_iter()
        .map(|(symbol, price_info)| PriceResponse::new(symbol, price_info))
        .collect();

    Ok(Json(MultiplePricesResponse {
        prices: price_responses,
    }))
}

/// Custom error wrapper for API responses
pub enum AppError {
    Portfolio(PortfolioError),
    BadRequest(String),
}

impl From<PortfolioError> for AppError {
    fn from(err: PortfolioError) -> Self {
        AppError::Portfolio(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match self {
            AppError::Portfolio(PortfolioError::FetchError(msg)) => {
                (StatusCode::BAD_GATEWAY, "fetch_error", msg)
            }
            AppError::Portfolio(PortfolioError::InvalidResponse(msg)) => {
                (StatusCode::BAD_GATEWAY, "invalid_response", msg)
            }
            AppError::Portfolio(PortfolioError::ParseError(msg)) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "parse_error", msg)
            }
            AppError::Portfolio(PortfolioError::HttpError(err)) => (
                StatusCode::BAD_GATEWAY,
                "http_error",
                err.to_string(),
            ),
            AppError::Portfolio(PortfolioError::SymbolNotFound) => (
                StatusCode::NOT_FOUND,
                "symbol_not_found",
                "Symbol not found or market closed".to_string(),
            ),
            AppError::Portfolio(PortfolioError::MissingData(msg)) => {
                (StatusCode::BAD_GATEWAY, "missing_data", msg)
            }
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", msg),
        };

        let body = Json(ErrorResponse::new(error_type.to_string(), message));
        (status, body).into_response()
    }
}
