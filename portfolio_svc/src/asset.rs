use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

/// Type of asset in the portfolio
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetType {
    Crypto,
    Stock,
}

/// Price information for an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceInfo {
    pub price: BigDecimal,
    pub change_24h: Option<BigDecimal>,
    pub change_percent_24h: Option<BigDecimal>,
}

impl PriceInfo {
    pub fn new(
        price: BigDecimal,
        change_24h: Option<BigDecimal>,
        change_percent_24h: Option<BigDecimal>,
    ) -> Self {
        Self {
            price,
            change_24h,
            change_percent_24h,
        }
    }
}
