use reqwest::Client;
use std::collections::HashMap;

use crate::asset::{AssetType, PriceInfo};
use crate::crypto_provider::CryptoProvider;
use crate::stock_provider::StockProvider;
use crate::Result;

/// Main service for fetching asset prices
/// 
/// This service acts as an orchestrator, delegating to specialized
/// providers for different asset types (crypto, stocks, etc.)
#[derive(Clone)]
pub struct PriceService {
    crypto_provider: CryptoProvider,
    stock_provider: StockProvider,
}

impl PriceService {
    /// Create a new PriceService with a shared HTTP client
    pub fn new() -> Self {
        let client = Client::new();
        Self {
            crypto_provider: CryptoProvider::new(client.clone()),
            stock_provider: StockProvider::new(client),
        }
    }

    /// Create a PriceService with a custom HTTP client
    pub fn with_client(client: Client) -> Self {
        Self {
            crypto_provider: CryptoProvider::new(client.clone()),
            stock_provider: StockProvider::new(client),
        }
    }

    /// Fetch price for any asset (crypto or stock)
    /// 
    /// # Arguments
    /// * `symbol` - The asset symbol (e.g., "BTCUSDT" for crypto, "1rPTSLA" for stock)
    /// * `asset_type` - The type of asset (Crypto or Stock)
    /// 
    /// # Returns
    /// Price information including current price and 24h changes
    pub async fn get_price(&self, symbol: &str, asset_type: AssetType) -> Result<PriceInfo> {
        match asset_type {
            AssetType::Crypto => self.crypto_provider.get_price(symbol).await,
            AssetType::Stock => self.stock_provider.get_price(symbol).await,
        }
    }

    /// Fetch cryptocurrency price from Binance
    /// 
    /// # Arguments
    /// * `symbol` - The crypto trading pair (e.g., "BTCUSDT")
    pub async fn get_crypto_price(&self, symbol: &str) -> Result<PriceInfo> {
        self.crypto_provider.get_price(symbol).await
    }

    /// Fetch stock price from Boursorama
    /// 
    /// # Arguments
    /// * `symbol` - The stock symbol from Boursorama (e.g., "1rPTSLA")
    pub async fn get_stock_price(&self, symbol: &str) -> Result<PriceInfo> {
        self.stock_provider.get_price(symbol).await
    }

    /// Fetch multiple crypto prices at once (batch operation)
    /// 
    /// # Arguments
    /// * `symbols` - List of crypto trading pairs
    /// 
    /// # Returns
    /// HashMap mapping symbols to their price information
    pub async fn get_multiple_crypto_prices(
        &self,
        symbols: &[String],
    ) -> Result<HashMap<String, PriceInfo>> {
        self.crypto_provider.get_multiple_prices(symbols).await
    }
}

impl Default for PriceService {
    fn default() -> Self {
        Self::new()
    }
}
