# Portfolio Service

A Rust service for fetching and managing asset prices (cryptocurrencies and stocks).

## Architecture

The service follows clean code principles with a modular architecture:

### Module Structure

```
portfolio_svc/
├── src/
│   ├── lib.rs              # Module exports and public API
│   ├── main.rs             # Binary entry point (example usage)
│   ├── asset.rs            # Asset types and data structures
│   ├── error.rs            # Custom error types
│   ├── config.rs           # API configuration constants
│   ├── price_service.rs    # Main orchestrator service
│   ├── crypto_provider.rs  # Cryptocurrency price provider (Binance)
│   └── stock_provider.rs   # Stock price provider (Boursorama)
└── Cargo.toml
```

### Key Components

#### 1. **PriceService** (Orchestrator)
- Main entry point for fetching asset prices
- Delegates to specialized providers based on asset type
- Provides a unified interface for all asset types

#### 2. **CryptoProvider**
- Handles cryptocurrency price fetching from Binance API
- Supports single and batch price queries
- Returns price with 24h change data

#### 3. **StockProvider**
- Handles stock price fetching from Boursorama API
- Parses complex API responses
- Calculates price changes

#### 4. **Error Handling**
- Custom `PortfolioError` type using `thiserror`
- Proper error propagation with `Result<T>`
- Descriptive error messages

#### 5. **Type Safety**
- `AssetType` enum for type-safe asset distinction
- `PriceInfo` struct for consistent price data
- Strongly typed throughout

## Usage Example

```rust
use portfolio_svc::{PriceService, AssetType};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = PriceService::new();
    
    // Fetch cryptocurrency price
    let btc_price = service.get_crypto_price("BTCUSDT").await?;
    println!("BTC: ${}", btc_price.price);
    
    // Fetch stock price
    let stock_price = service.get_stock_price("1rPTSLA").await?;
    println!("Tesla: €{}", stock_price.price);
    
    // Generic fetch
    let price = service.get_price("BTCUSDT", AssetType::Crypto).await?;
    
    Ok(())
}
```

## Clean Code Principles Applied

1. **Single Responsibility Principle (SRP)**
   - Each module has one clear responsibility
   - Providers handle only their specific data source

2. **Separation of Concerns**
   - API configuration separated into `config.rs`
   - Error types centralized in `error.rs`
   - Asset types and structures in `asset.rs`

3. **Dependency Inversion**
   - `PriceService` depends on abstractions (providers)
   - Easy to add new providers or swap implementations

4. **Open/Closed Principle**
   - Easy to extend with new asset types
   - No modification needed to add new providers

5. **Clear Naming**
   - Descriptive function and variable names
   - Self-documenting code with doc comments

6. **Error Handling**
   - Proper `Result` types throughout
   - No panic! or unwrap() in production code
   - Meaningful error messages

## Benefits of This Structure

- **Maintainability**: Easy to locate and modify specific functionality
- **Testability**: Each component can be tested independently
- **Scalability**: Simple to add new asset types or provider
- **Readability**: Clear module boundaries and responsibilities
- **Reusability**: Components can be used independently

## Future Enhancements

- Add caching layer for price data
- Implement rate limiting for API calls
- Add more providers (Yahoo Finance, CoinGecko, etc.)
- WebSocket support for real-time prices
- Database integration for historical data
