use bigdecimal::BigDecimal;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::str::FromStr;

use crate::asset::PriceInfo;
use crate::config::BINANCE_API_BASE;
use crate::error::PortfolioError;
use crate::Result;

/// Response structure from Binance API
#[derive(Debug, Deserialize)]
struct BinanceTicker {
    #[serde(rename = "lastPrice")]
    last_price: String,
    #[serde(rename = "priceChange")]
    price_change: String,
    #[serde(rename = "priceChangePercent")]
    price_change_percent: String,
}

/// Provider for fetching cryptocurrency prices from Binance
#[derive(Clone)]
pub struct CryptoProvider {
    client: Client,
}

impl CryptoProvider {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Fetch single cryptocurrency price from Binance
    pub async fn get_price(&self, symbol: &str) -> Result<PriceInfo> {
        let url = format!("{}/ticker/24hr?symbol={}", BINANCE_API_BASE, symbol);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(PortfolioError::FetchError(format!(
                "Binance API error: {}",
                error_text
            )));
        }

        let ticker: BinanceTicker = response
            .json()
            .await
            .map_err(|e| PortfolioError::ParseError(e.to_string()))?;

        self.parse_ticker(&ticker)
    }

    /// Fetch multiple cryptocurrency prices at once (batch operation)
    pub async fn get_multiple_prices(
        &self,
        symbols: &[String],
    ) -> Result<HashMap<String, PriceInfo>> {
        let url = format!("{}/ticker/24hr", BINANCE_API_BASE);
        let response = self.client.get(&url).send().await?;

        let tickers: Vec<HashMap<String, serde_json::Value>> = response
            .json()
            .await
            .map_err(|e| PortfolioError::ParseError(e.to_string()))?;

        let mut results = HashMap::new();

        for ticker in tickers {
            if let Some(symbol) = ticker.get("symbol").and_then(|v| v.as_str()) {
                if symbols.contains(&symbol.to_string()) {
                    if let Some(price_info) = self.try_parse_ticker_map(&ticker) {
                        results.insert(symbol.to_string(), price_info);
                    }
                }
            }
        }

        Ok(results)
    }

    /// Parse a BinanceTicker into PriceInfo
    fn parse_ticker(&self, ticker: &BinanceTicker) -> Result<PriceInfo> {
        let price = BigDecimal::from_str(&ticker.last_price)
            .map_err(|e| PortfolioError::ParseError(format!("Invalid price: {}", e)))?;

        let change_24h = BigDecimal::from_str(&ticker.price_change).ok();
        let change_percent_24h = BigDecimal::from_str(&ticker.price_change_percent).ok();

        Ok(PriceInfo::new(price, change_24h, change_percent_24h))
    }

    /// Try to parse a ticker from a HashMap (used in batch operations)
    fn try_parse_ticker_map(
        &self,
        ticker: &HashMap<String, serde_json::Value>,
    ) -> Option<PriceInfo> {
        let price_str = ticker.get("lastPrice")?.as_str()?;
        let change_str = ticker.get("priceChange")?.as_str()?;
        let percent_str = ticker.get("priceChangePercent")?.as_str()?;

        let price = BigDecimal::from_str(price_str).ok()?;
        let change = BigDecimal::from_str(change_str).ok();
        let percent = BigDecimal::from_str(percent_str).ok();

        Some(PriceInfo::new(price, change, percent))
    }
}
