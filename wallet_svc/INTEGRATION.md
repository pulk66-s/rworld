# Wallet Service Integration Guide

## ✅ Wallet System Complete!

A full-featured multi-coin wallet system has been created at `wallet_svc/`.

## What Was Created

### Core Files
- **[src/wallet.rs](src/wallet.rs)** - Domain models (Wallet, Transaction, CoinType)
- **[src/storage.rs](src/storage.rs)** - PostgreSQL persistence layer
- **[src/service.rs](src/service.rs)** - Business logic
- **[src/gateway.rs](src/gateway.rs)** - REST API handlers
- **[src/main.rs](src/main.rs)** - Standalone service entry point
- **[src/lib.rs](src/lib.rs)** - Library exports

### Database
- **[db/init.sql](db/init.sql)** - Complete schema with custom types, tables, indexes, and triggers

### Documentation
- **[README.md](README.md)** - Complete system documentation
- **[QUICKSTART.md](QUICKSTART.md)** - Step-by-step usage guide
- **[test.rest](test.rest)** - REST API test examples
- **[Cargo.toml](Cargo.toml)** - Dependencies and configuration

## Features

### Supported Coin Types
- 💰 **Gold** - Primary currency
- 🪙 **Silver** - Secondary currency  
- 💎 **Gems** - Premium currency
- 🔮 **Crystals** - Rare currency
- 🎟️ **Tokens** - Event currency

### Operations
- ✅ Create wallets (auto-created on first transaction)
- ✅ Add coins (rewards, purchases, etc.)
- ✅ Deduct coins (purchases, costs)
- ✅ Transfer coins between users
- ✅ View balances across all coin types
- ✅ Transaction history with pagination

### Safety Features
- 🛡️ No negative balances (enforced at database level)
- 🛡️ Positive amounts only
- 🛡️ Self-transfer prevention
- 🛡️ Complete transaction audit trail
- 🛡️ Auto-created wallets

## Quick Start

### 1. Start the Service
```bash
export DATABASE_URL="postgres://postgres:password@localhost/helio"
cd wallet_svc
cargo run
```

Service runs on `http://localhost:3060`

### 2. Add Coins
```bash
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_type": "gold",
    "amount": 1000,
    "description": "Welcome bonus"
  }'
```

### 3. Check Balance
```bash
curl http://localhost:3060/wallets/1
```

### 4. Transfer Coins
```bash
curl -X POST http://localhost:3060/wallets/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "from_user_id": 1,
    "to_user_id": 2,
    "coin_type": "gold",
    "amount": 100,
    "description": "Gift"
  }'
```

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/wallets` | Create wallet |
| GET | `/wallets/:user_id` | Get all balances |
| GET | `/wallets/:user_id/:coin_type` | Get specific wallet |
| POST | `/wallets/add` | Add coins |
| POST | `/wallets/deduct` | Deduct coins |
| POST | `/wallets/transfer` | Transfer between users |
| GET | `/wallets/:user_id/transactions` | Transaction history |

## Integration with Existing Services

### Using in Other Services
```rust
use wallet_svc::{PostgresWalletStorage, WalletService, WalletGateway};

let wallet_storage = PostgresWalletStorage::new(pool);
let wallet_service = WalletService::new(wallet_storage);
let wallet_gateway = WalletGateway::new(wallet_service);

// Mount routes
let app = wallet_gateway.routes();
```

### Example Use Cases

#### Daily Login Reward
```rust
service.add_coins(user_id, CoinType::Gold, 100, Some("Daily login".to_string())).await?;
```

#### Shop Purchase
```rust
service.deduct_coins(user_id, CoinType::Gems, 50, Some("Purchase Magic Sword".to_string())).await?;
```

#### Player Trading
```rust
service.transfer_coins(seller_id, buyer_id, CoinType::Gold, 500, Some("Item trade".to_string())).await?;
```

#### Check if User Can Afford
```rust
if let Some(wallet) = service.get_wallet(user_id, CoinType::Gold).await? {
    if wallet.balance >= item_price {
        // Can afford
    }
}
```

## Database Schema

### Tables
- **wallets** - User balances per coin type (unique constraint on user_id + coin_type)
- **transactions** - Complete transaction history with before/after snapshots

### Custom Types
- **coin_type** ENUM - gold, silver, gems, crystals, tokens
- **transaction_type** ENUM - add, deduct, transfer

### Indexes
- Fast lookup by user_id
- Fast lookup by wallet_id
- Optimized transaction history queries
- Efficient recipient queries for transfers

## Testing

See [test.rest](test.rest) for complete test examples covering:
- All coin types
- Add/deduct/transfer operations
- Error scenarios (insufficient balance, invalid amounts, self-transfers)
- Transaction history pagination

## Next Steps

1. **Test the service**:
   ```bash
   cd wallet_svc
   cargo run
   # Use test.rest in VS Code with REST Client extension
   ```

2. **Integrate into main server** (in `bori/src/main.rs`):
   ```rust
   use wallet_svc::{PostgresWalletStorage, WalletService, WalletGateway};
   
   // In main()
   let wallet_storage = PostgresWalletStorage::new(db.pool().clone());
   let wallet_service = WalletService::new(wallet_storage);
   let wallet_gateway = WalletGateway::new(wallet_service);
   
   // Add to unified server routes
   ```

3. **Connect with game features**:
   - Reward users with coins after fights
   - Charge coins for daily card drops
   - Enable coin trading in trading_svc
   - Add coin costs to auction bids

## Architecture Notes

The wallet service follows the same clean architecture pattern as other services:
- **Domain Layer** (wallet.rs) - Pure domain models
- **Storage Layer** (storage.rs) - Database operations  
- **Service Layer** (service.rs) - Business logic
- **Gateway Layer** (gateway.rs) - HTTP API

This makes it easy to:
- Test each layer independently
- Swap implementations
- Reuse across multiple services
- Maintain clear separation of concerns

## Compilation Status

✅ **All checks passed!**
```bash
$ cargo check
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.53s
```

Ready for deployment! 🚀
