use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

use crate::asset::PriceInfo;

/// Request to get multiple crypto prices
#[derive(Debug, Deserialize)]
pub struct GetMultiplePricesRequest {
    pub symbols: Vec<String>,
}

/// Response for price information
#[derive(Debug, Serialize)]
pub struct PriceResponse {
    pub symbol: String,
    pub price: BigDecimal,
    pub change_24h: Option<BigDecimal>,
    pub change_percent_24h: Option<BigDecimal>,
}

impl PriceResponse {
    pub fn new(symbol: String, price_info: PriceInfo) -> Self {
        Self {
            symbol,
            price: price_info.price,
            change_24h: price_info.change_24h,
            change_percent_24h: price_info.change_percent_24h,
        }
    }
}

/// Response for multiple prices
#[derive(Debug, Serialize)]
pub struct MultiplePricesResponse {
    pub prices: Vec<PriceResponse>,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

impl ErrorResponse {
    pub fn new(error: String, message: String) -> Self {
        Self { error, message }
    }
}
