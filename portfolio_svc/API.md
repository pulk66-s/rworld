# Portfolio Service - HTTP API

A REST API service for fetching real-time cryptocurrency and stock prices.

## Features

- Fetch cryptocurrency prices from Binance
- Fetch stock prices from Boursorama
- Batch operations for multiple crypto prices
- Clean architecture with proper error handling
- CORS enabled for browser access

## Running the Service

```bash
cd portfolio_svc
cargo run
```

The service will start on `http://0.0.0.0:3000`

## API Endpoints

### Health Check

```http
GET /health
```

**Response:**
```json
{
  "status": "ok",
  "service": "portfolio_svc"
}
```

### Get Cryptocurrency Price

```http
GET /api/crypto/:symbol
```

**Example:**
```bash
curl http://localhost:3000/api/crypto/BTCUSDT
```

**Response:**
```json
{
  "symbol": "BTCUSDT",
  "price": "52000.50",
  "change_24h": "1200.30",
  "change_percent_24h": "2.35"
}
```

### Get Stock Price

```http
GET /api/stock/:symbol
```

**Example:**
```bash
curl http://localhost:3000/api/stock/1rPTSLA
```

**Response:**
```json
{
  "symbol": "1rPTSLA",
  "price": "890.25",
  "change_24h": "-5.75",
  "change_percent_24h": "-0.64"
}
```

### Get Price by Asset Type

```http
GET /api/price/:asset_type/:symbol
```

**Parameters:**
- `asset_type`: Either `crypto` or `stock`
- `symbol`: The asset symbol

**Example:**
```bash
curl http://localhost:3000/api/price/crypto/ETHUSDT
curl http://localhost:3000/api/price/stock/1rPAAPL
```

### Get Multiple Crypto Prices (Batch)

```http
POST /api/crypto/batch
Content-Type: application/json
```

**Request Body:**
```json
{
  "symbols": ["BTCUSDT", "ETHUSDT", "BNBUSDT"]
}
```

**Example:**
```bash
curl -X POST http://localhost:3000/api/crypto/batch \
  -H "Content-Type: application/json" \
  -d '{"symbols": ["BTCUSDT", "ETHUSDT"]}'
```

**Response:**
```json
{
  "prices": [
    {
      "symbol": "BTCUSDT",
      "price": "52000.50",
      "change_24h": "1200.30",
      "change_percent_24h": "2.35"
    },
    {
      "symbol": "ETHUSDT",
      "price": "3200.75",
      "change_24h": "85.20",
      "change_percent_24h": "2.73"
    }
  ]
}
```

## Error Responses

All errors return a JSON response with the following structure:

```json
{
  "error": "error_type",
  "message": "Human-readable error message"
}
```

**HTTP Status Codes:**
- `400` - Bad Request (invalid parameters)
- `404` - Symbol not found or market closed
- `500` - Internal server error
- `502` - Bad Gateway (upstream API error)

## Environment Variables

```bash
# Set log level (optional)
RUST_LOG=portfolio_svc=debug,tower_http=debug
```

## Testing

See [test.rest](../test.rest) for REST Client examples.

Or use curl:

```bash
# Health check
curl http://localhost:3000/health

# Get crypto price
curl http://localhost:3000/api/crypto/BTCUSDT

# Get stock price
curl http://localhost:3000/api/stock/1rPTSLA

# Batch crypto prices
curl -X POST http://localhost:3000/api/crypto/batch \
  -H "Content-Type: application/json" \
  -d '{"symbols": ["BTCUSDT", "ETHUSDT", "BNBUSDT"]}'
```

## Architecture

The service follows clean code principles:

```
portfolio_svc/
├── asset.rs           # Asset types and price data structures
├── config.rs          # API configuration constants
├── crypto_provider.rs # Binance cryptocurrency provider
├── dto.rs             # Data transfer objects (requests/responses)
├── error.rs           # Custom error types
├── handlers.rs        # HTTP request handlers
├── lib.rs             # Public API exports
├── main.rs            # Application entry point
├── price_service.rs   # Business logic orchestrator
├── router.rs          # HTTP route definitions
└── stock_provider.rs  # Boursorama stock provider
```

Each module has a single responsibility, making the code maintainable and testable.
