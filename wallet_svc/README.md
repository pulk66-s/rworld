# Wallet Service

A multi-coin wallet system with **dynamic coin management** - create and manage custom coin types at runtime!

## Features

- **🎯 Dynamic Coin Management**: Create, update, and deactivate coin types through the API (no code changes needed!)
- **💰 Multiple Pre-configured Coins**: Includes Gold, Silver, Gems, Crystals, and Tokens
- **➕ Add Custom Coins**: Define new currencies on-the-fly for events, promotions, or game mechanics
- **✨ Balance Management**: Add, deduct, and transfer coins between users
- **📜 Transaction History**: Complete audit trail of all wallet operations
- **🔄 Automatic Wallet Creation**: Wallets are created automatically on first transaction
- **🗄️ PostgreSQL Storage**: Persistent storage with transaction support
- **🌐 REST API**: Clean HTTP API for coin and wallet operations

## Architecture

```
┌─────────────┐
│   Gateway   │  HTTP REST API
└──────┬──────┘
       │
┌──────▼──────┐
│   Service   │  Business Logic (Coin + Wallet Services)
└──────┬──────┘
       │
┌──────▼──────┐
│   Storage   │  Database Layer (Coin + Wallet Storage)
└──────┬──────┘
       │
┌──────▼──────┐
│  PostgreSQL │  coins, wallets, transactions tables
└─────────────┘
```

## Coin System

### Pre-configured Coins

The system includes 5 default coins:

- **Gold** (`coin_id: 1`): Primary currency for trading and purchases
- **Silver** (`coin_id: 2`): Secondary currency for common items
- **Gems** (`coin_id: 3`): Premium currency for special items
- **Crystals** (`coin_id: 4`): Rare currency for exclusive content
- **Tokens** (`coin_id: 5`): Event currency for limited-time rewards

### Dynamic Coin Creation

Create new coin types at runtime without code changes:

```bash
# Create a new "Diamonds" currency
POST /coins
{
  "code": "diamonds",
  "name": "Diamonds",
  "description": "Ultra-rare premium currency",
  "icon_url": "https://example.com/diamonds.png",
  "display_order": 10
}

# Response includes coin_id: 6 which you can use in wallet operations
```

Then immediately use it:
```bash
POST /wallets/add
{
  "user_id": 100,
  "coin_id": 6,  # The newly created diamonds coin
  "amount": 50
}
```

## Database Schema

### Coins Table
- `coin_id`: Primary key (auto-generated)
- `code`: Unique coin code (e.g., "gold", "diamonds")
- `name`: Display name
- `description`: Optional description
- `icon_url`: Optional icon URL
- `is_active`: Enable/disable coins without deleting
- `display_order`: Sort order for UI display
- `created_at`, `updated_at`: Timestamps

### Wallets Table
- `wallet_id`: Primary key
- `user_id`: User identifier
- `coin_id`: Foreign key to coins table
- `balance`: Current balance (cannot be negative)
- `created_at`, `updated_at`: Timestamps
- **Unique constraint**: (user_id, coin_id) - one wallet per coin per user

### Transactions Table
- `transaction_id`: Primary key
- `wallet_id`: Reference to wallet
- `user_id`: User who performed the transaction
- `coin_id`: Foreign key to coins table
- `transaction_type`: add, deduct, or transfer
- `amount`: Transaction amount
- `balance_before`, `balance_after`: Balance snapshots
- `recipient_user_id`: For transfers
- `description`: Optional description
- `created_at`: Timestamp

## API Endpoints

### Coin Management

#### List All Coins
```http
GET /coins
```
Returns all active coins (or all coins with `?include_inactive=true`)

#### Get Coin by ID
```http
GET /coins/{coin_id}
```

#### Get Coin by Code
```http
GET /coins/code/{code}
```

#### Create Coin
```http
POST /coins
{
  "code": "rubies",
  "name": "Rubies",
  "description": "Event-exclusive currency",
  "icon_url": "optional-url",
  "display_order": 10
}
```

#### Update Coin
```http
PUT /coins/{coin_id}
{
  "name": "Updated Name",
  "description": "Updated description",
  "is_active": true,
  "display_order": 5
}
```

#### Deactivate Coin (Soft Delete)
```http
POST /coins/{coin_id}/deactivate
```
Marks coin as inactive while preserving existing wallets/transactions

#### Delete Coin (Permanent)
```http
DELETE /coins/{coin_id}
```
**Warning**: Only works if no wallets exist for this coin

### Wallet Operations

#### Create Wallet
```http
POST /wallets
{
  "user_id": 1,
  "coin_id": 1
}
```

#### Get User Balances
```http
GET /wallets/users/{user_id}
```
Returns all coin balances for a user with embedded coin details.

#### Get Specific Wallet
```http
GET /wallets/users/{user_id}/coins/{coin_id}
```

#### Add Coins
```http
POST /wallets/add
{
  "user_id": 1,
  "coin_id": 1,
  "amount": 100,
  "description": "Quest reward"
}
```

#### Deduct Coins
```http
POST /wallets/deduct
{
  "user_id": 1,
  "coin_id": 1,
  "amount": 50,
  "description": "Purchase item"
}
```

#### Transfer Coins
```http
POST /wallets/transfer
{
  "from_user_id": 1,
  "to_user_id": 2,
  "coin_id": 1,
  "amount": 25,
  "description": "Gift"
}
```

#### Get Transaction History
```http
GET /wallets/users/{user_id}/transactions?limit=50&offset=0
```

## Usage

### Standalone Service

```bash
export DATABASE_URL="postgres://user:password@localhost/dbname"
cd wallet_svc
cargo run --bin wallet_svc
```

Service listens on `0.0.0.0:3060`

### As Library

```rust
use wallet_svc::{PostgresWalletStorage, WalletService, WalletGateway};
use sqlx::PgPool;

let pool = PgPool::connect(&database_url).await?;
let storage = PostgresWalletStorage::new(pool);
let service = WalletService::new(storage);  // Implements both CoinServiceTrait and WalletServiceTrait
let gateway = WalletGateway::new(service);

let app = gateway.routes();
// Mount the app in your server
```

## Business Rules

1. **No Negative Balances**: Balances cannot go below zero
2. **Positive Amounts**: All transaction amounts must be greater than zero
3. **Self-Transfer Prevention**: Users cannot transfer to themselves
4. **Automatic Creation**: Wallets are created automatically when needed
5. **Transaction Logging**: All operations are logged in the transactions table

## Error Handling

- `400 Bad Request`: Invalid amount, insufficient balance, or same user transfer
- `404 Not Found`: Wallet doesn't exist (for deduct/transfer operations)
- `500 Internal Server Error`: Database errors

## Testing

See [test.rest](test.rest) for API test examples.

## Future Enhancements

- **Escrow System**: Hold coins in escrow for trades
- **Multi-Currency Conversion**: Exchange between coin types
- **Spending Limits**: Daily/weekly spending caps
- **Coin Expiry**: Time-limited special coins
- **Rewards System**: Automated reward distribution
- **Batch Operations**: Process multiple transactions at once
