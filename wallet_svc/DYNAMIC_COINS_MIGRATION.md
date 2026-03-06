# Dynamic Coin Management - Migration Summary

## Overview

The wallet service has been upgraded from **enum-based hardcoded coin types** to a **dynamic database-driven coin system**. You can now create, update, and manage coin types at runtime through the API without code changes!

## What Changed

### Before (Enum-Based)
```rust
pub enum CoinType {
    Gold,
    Silver,
    Gems,
    Crystals,
    Tokens,
}
```
- 5 hardcoded coin types
- Required code changes to add new coins
- Stored as PostgreSQL ENUM in database

### After (Entity-Based)
```rust
pub struct Coin {
    pub coin_id: CoinId,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub is_active: bool,
    pub display_order: i32,
    // timestamps...
}
```
- Unlimited coin types stored in database
- Add/remove coins via REST API
- Full CRUD operations for coin management

## Architecture Changes

### New Components

#### 1. **Coin Entity** (`wallet.rs`)
- `Coin`: Core entity with all coin properties
- `CoinId`: Type alias for i32 (database primary key)
- `WalletWithCoin`: Embeds coin details in wallet responses
- `TransactionWithCoin`: Embeds coin details in transaction responses

#### 2. **CoinStorage Trait** (`storage.rs`)
```rust
#[async_trait::async_trait]
pub trait CoinStorage: Send + Sync {
    async fn create_coin(...) -> WalletStorageResult<Coin>;
    async fn get_coin_by_id(...) -> WalletStorageResult<Option<Coin>>;
    async fn get_coin_by_code(...) -> WalletStorageResult<Option<Coin>>;
    async fn list_coins(...) -> WalletStorageResult<Vec<Coin>>;
    async fn update_coin(...) -> WalletStorageResult<Coin>;
    async fn delete_coin(...) -> WalletStorageResult<()>;
}
```

#### 3. **CoinServiceTrait** (`service.rs`)
Business logic for coin management operations

#### 4. **Coin Management Endpoints** (`gateway.rs`)
- `POST /coins` - Create new coin
- `GET /coins` - List all coins
- `GET /coins/{coin_id}` - Get coin by ID
- `GET /coins/code/{code}` - Get coin by code
- `PUT /coins/{coin_id}` - Update coin
- `POST /coins/{coin_id}/deactivate` - Soft delete
- `DELETE /coins/{coin_id}` - Hard delete

### Modified Components

#### Wallet Operations
All wallet endpoints now use `coin_id` instead of `coin_type`:

**Before:**
```http
POST /wallets/add
{
  "user_id": 1,
  "coin_type": "gold",
  "amount": 100
}
```

**After:**
```http
POST /wallets/add
{
  "user_id": 1,
  "coin_id": 1,
  "amount": 100
}
```

#### Database Schema

**New Table: `coins`**
```sql
CREATE TABLE coins (
    coin_id SERIAL PRIMARY KEY,
    code VARCHAR(50) UNIQUE NOT NULL,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    icon_url TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    display_order INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

**Modified Tables:**
- `wallets.coin_type` → `wallets.coin_id` (foreign key)
- `transactions.coin_type` → `transactions.coin_id` (foreign key)

**Default Coins:**
5 pre-configured coins are inserted during initialization:
1. Gold (coin_id: 1)
2. Silver (coin_id: 2)
3. Gems (coin_id: 3)
4. Crystals (coin_id: 4)
5. Tokens (coin_id: 5)

## Migration Impact

### Breaking Changes

1. **API Endpoints Use coin_id**
   - All wallet operations now require `coin_id` (integer) instead of `coin_type` (string)
   - Endpoint paths changed: `/wallets/users/{user_id}` instead of `/wallets/{user_id}`

2. **Response Format**
   - Wallet and transaction responses now include full `coin` object instead of just `coin_type` string
   
   ```json
   {
     "wallet": {
       "wallet_id": 1,
       "user_id": 100,
       "coin": {
         "coin_id": 1,
         "code": "gold",
         "name": "Gold",
         "description": "Primary currency",
         ...
       },
       "balance": 1000
     }
   }
   ```

3. **Database Schema**
   - Requires database migration (coins table, foreign key changes)
   - Existing data will need migration if upgrading from old version

### Non-Breaking Changes

- All existing functionality (add/deduct/transfer) works the same way
- Transaction history still works
- Balance queries still work
- Same business logic and validation

## Benefits

1. **🚀 Runtime Flexibility**: Add new coin types without deploying code
2. **🎮 Event Currencies**: Create temporary coins for events, then deactivate after
3. **💎 Custom Currencies**: Different game modes can have unique currencies
4. **🎨 Rich Metadata**: Store descriptions, icons, display order for UI
5. **♻️ Soft Delete**: Deactivate coins while preserving transaction history
6. **🔍 Better Queries**: Filter by active/inactive coins, search by code

## Example Use Cases

### 1. Seasonal Event
```bash
# Create Halloween event currency
POST /coins
{
  "code": "halloween_candy",
  "name": "Halloween Candy",
  "description": "Collectible during Halloween 2024",
  "display_order": 100
}

# After event ends, deactivate
POST /coins/7/deactivate
```

### 2. Dynamic Game Modes
```bash
# PvP Arena currency
POST /coins { "code": "glory_points", "name": "Glory Points", ... }

# Raid currency
POST /coins { "code": "raid_tokens", "name": "Raid Tokens", ... }

# Guild currency
POST /coins { "code": "guild_credits", "name": "Guild Credits", ... }
```

### 3. A/B Testing
```bash
# Create experimental currency for test group
POST /coins { "code": "test_coins", "name": "Test Coins", ... }

# After test, delete if not needed
DELETE /coins/10
```

## Testing

The system was successfully tested with dynamic coin creation:

```bash
# Created new "Diamonds" coin
POST /coins → coin_id: 6

# Created wallet and added balance
POST /wallets { user_id: 100, coin_id: 6 }
POST /wallets/add { user_id: 100, coin_id: 6, amount: 50 }

# All operations worked with dynamic coin
✅ Wallet creation
✅ Balance updates
✅ Transaction history
✅ Transfers
```

## Files Modified

### Core Implementation
- `src/wallet.rs` - Domain models (Coin entity, wrapper types)
- `src/storage.rs` - CoinStorage + WalletStorage traits, PostgreSQL implementation
- `src/service.rs` - CoinServiceTrait + WalletServiceTrait business logic
- `src/gateway.rs` - REST API endpoints for coins and wallets
- `src/lib.rs` - Public exports
- `src/main.rs` - Service startup (updated endpoint listing)

### Database
- `db/init.sql` - New coins table, modified wallets/transactions tables

### Documentation
- `README.md` - Updated with dynamic coin management
- `QUICKSTART.md` - Added coin management examples
- `test.rest` - Updated all endpoints to use coin_id
- `DYNAMIC_COINS_MIGRATION.md` - This file (migration guide)

## Compilation Status

✅ All code compiles successfully
✅ No warnings (except in other services)
✅ Service starts and runs correctly
✅ Runtime tested with dynamic coin creation

## Next Steps

1. **For Existing Installations**: Run database migration to update schema
2. **For New Users**: Schema is initialized automatically on first run
3. **Client Integration**: Update clients to use `coin_id` instead of `coin_type`
4. **Admin UI**: Consider building admin interface for coin management
5. **Validation**: Add business rules for coin creation (e.g., max coins per user)

## Support

See the updated documentation:
- [README.md](README.md) - Complete API reference
- [QUICKSTART.md](QUICKSTART.md) - Quick start guide with examples
- [test.rest](test.rest) - Full test suite

## Summary

The wallet service now supports **unlimited dynamic coin types** with full CRUD operations through a REST API. The system maintains backward compatibility in terms of functionality while providing a much more flexible and scalable architecture for managing virtual currencies.

**Key Takeaway**: You can now create new coin types instantly through the API without any code changes or deployments! 🎉
