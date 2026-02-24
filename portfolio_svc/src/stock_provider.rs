use bigdecimal::BigDecimal;
use reqwest::Client;
use std::str::FromStr;

use crate::asset::PriceInfo;
use crate::config::BOURSORAMA_API_BASE;
use crate::error::PortfolioError;
use crate::Result;

/// Provider for fetching stock prices from Boursorama
#[derive(Clone)]
pub struct StockProvider {
    client: Client,
}

impl StockProvider {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Fetch stock price from Boursorama
    pub async fn get_price(&self, symbol: &str) -> Result<PriceInfo> {
        let url = format!(
            "{}/GetTicksEOD?symbol={}&length=1&period=0",
            BOURSORAMA_API_BASE, symbol
        );

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Err(PortfolioError::SymbolNotFound);
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| PortfolioError::ParseError(e.to_string()))?;

        self.parse_boursorama_response(&json)
    }

    /// Parse the Boursorama API response
    fn parse_boursorama_response(&self, json: &serde_json::Value) -> Result<PriceInfo> {
        let data = json
            .get("d")
            .ok_or_else(|| PortfolioError::MissingData("Missing 'd' field".to_string()))?;

        let current_price = self.extract_current_price(data)?;
        let prev_price = self.extract_previous_price(data);

        let price = BigDecimal::from_str(&current_price.to_string())
            .map_err(|e| PortfolioError::ParseError(format!("Invalid price: {}", e)))?;

        let (change_24h, change_percent_24h) = if let Some(prev) = prev_price {
            self.calculate_changes(&price, prev)?
        } else {
            (None, None)
        };

        Ok(PriceInfo::new(price, change_24h, change_percent_24h))
    }

    /// Extract current price from API response
    fn extract_current_price(&self, data: &serde_json::Value) -> Result<f64> {
        let qd = data
            .get("qd")
            .ok_or_else(|| PortfolioError::MissingData("Missing 'qd' field".to_string()))?;

        qd.get("c")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| PortfolioError::MissingData("Missing current price".to_string()))
    }

    /// Extract previous price from API response (if available)
    fn extract_previous_price(&self, data: &serde_json::Value) -> Option<f64> {
        data.get("qv")
            .and_then(|v| v.get("c"))
            .and_then(|v| v.as_f64())
    }

    /// Calculate price changes (absolute and percentage)
    fn calculate_changes(
        &self,
        current: &BigDecimal,
        previous: f64,
    ) -> Result<(Option<BigDecimal>, Option<BigDecimal>)> {
        let prev_decimal = BigDecimal::from_str(&previous.to_string())
            .map_err(|e| PortfolioError::ParseError(format!("Invalid previous price: {}", e)))?;

        let change = current - &prev_decimal;
        let percent = if prev_decimal > BigDecimal::from(0) {
            (&change / &prev_decimal) * BigDecimal::from(100)
        } else {
            BigDecimal::from(0)
        };

        Ok((Some(change), Some(percent)))
    }
}
