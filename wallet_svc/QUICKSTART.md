# Wallet Service Quick Start

## Setup & Run

1. **Set database URL**:
   ```bash
   export DATABASE_URL="postgres://user:password@localhost/dbname"
   ```

2. **Run the service**:
   ```bash
   cd wallet_svc
   cargo run --bin wallet_svc
   ```

   Service listens on `0.0.0.0:3060`

## Quick Test - Dynamic Coin Management

### 1. List Available Coins
```bash
curl http://localhost:3060/coins | jq
```

You'll see 5 default coins: Gold, Silver, Gems, Crystals, Tokens

### 2. Create a Custom Coin (NEW!)
```bash
curl -X POST http://localhost:3060/coins \
  -H "Content-Type: application/json" \
  -d '{
    "code": "diamonds",
    "name": "Diamonds",
    "description": "Ultra-rare premium currency",
    "display_order": 5
  }' | jq
```

Response includes `coin_id: 6` which you can use immediately!

### 3. Create Wallet with Your Custom Coin
```bash
curl -X POST http://localhost:3060/wallets \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 100,
    "coin_id": 6
  }' | jq
```

### 4. Add Diamonds to Wallet
```bash
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 100,
    "coin_id": 6,
    "amount": 50,
    "description": "Premium purchase bonus"
  }' | jq
```

## Quick Test - Basic Wallet Operations

### 1. Create Gold Wallet for User 1
```bash
curl -X POST http://localhost:3060/wallets \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 1
  }' | jq
```

### 2. Add 1000 Gold Coins
```bash
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 1,
    "amount": 1000,
    "description": "Starting bonus"
  }' | jq
```

### 3. Check User Balance
```bash
curl http://localhost:3060/wallets/users/1 | jq
```

### 4. Add Different Coin Types
```bash
# Add Silver (coin_id: 2)
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 2,
    "amount": 5000,
    "description": "Daily reward"
  }' | jq

# Add Gems (coin_id: 3)
# Add Gems (coin_id: 3)
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 3,
    "amount": 100,
    "description": "Quest completion"
  }' | jq
```

### 5. Deduct Coins (Purchase)
```bash
curl -X POST http://localhost:3060/wallets/deduct \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 1,
    "amount": 250,
    "description": "Purchased sword"
  }' | jq
```

### 6. Transfer Coins to Another User
```bash
# First, give User 2 some gold
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 2,
    "coin_id": 1,
    "amount": 100
  }' | jq

# Transfer from User 1 to User 2
curl -X POST http://localhost:3060/wallets/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "from_user_id": 1,
    "to_user_id": 2,
    "coin_id": 1,
    "amount": 50,
    "description": "Gift from friend"
  }' | jq
```

### 7. View Transaction History
```bash
curl http://localhost:3060/wallets/users/1/transactions | jq
```

### 8. Check All Balances
```bash
curl http://localhost:3060/wallets/users/1 | jq
curl http://localhost:3060/wallets/users/2 | jq
```

## Advanced Coin Management

### Update a Coin
```bash
curl -X PUT http://localhost:3060/coins/6 \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Premium Diamonds",
    "description": "Ultra-rare premium currency - Enhanced",
    "display_order": 10
  }' | jq
```

### Get Coin by Code
```bash
curl http://localhost:3060/coins/code/diamonds | jq
```

### Deactivate a Coin (Soft Delete)
```bash
curl -X POST http://localhost:3060/coins/6/deactivate | jq
```

This keeps all existing wallets and transactions but prevents creating new wallets with this coin.

## Common Use Cases

### 1. Seasonal Event Currency
Create a temporary coin for an event:
```bash
curl -X POST http://localhost:3060/coins \
  -H "Content-Type: application/json" \
  -d '{
    "code": "halloween_tokens",
    "name": "Halloween Tokens",
    "description": "Collectible tokens for Halloween 2024 event",
    "display_order": 100
  }' | jq
```

After the event, deactivate it:
```bash
curl -X POST http://localhost:3060/coins/7/deactivate | jq
```

### 2. Multi-Coin User Profile
Get all balances for a user showing all their coins:
```bash
curl http://localhost:3060/wallets/users/1 | jq '.balance'
```

### 3. Premium Currency Management
```bash
# Create premium currency
curl -X POST http://localhost:3060/coins \
  -H "Content-Type: application/json" \
  -d '{
    "code": "vip_points",
    "name": "VIP Points",
    "description": "Exclusive currency for VIP members",
    "display_order": 99
  }' | jq

# Grant to VIP user
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 8,
    "amount": 500,
    "description": "VIP membership bonus"
  }' | jq
```

## Error Handling

### Insufficient Balance
```bash
curl -X POST http://localhost:3060/wallets/deduct \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 1,
    "amount": 999999,
    "description": "Too expensive"
  }'
# Returns 400: Insufficient balance
```

### Invalid Coin
```bash
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "coin_id": 999,
    "amount": 100
  }'
# Returns 404: Coin not found
```

### Duplicate Coin Code
```bash
curl -X POST http://localhost:3060/coins \
  -H "Content-Type: application/json" \
  -d '{
    "code": "gold",
    "name": "Duplicate",
    "display_order": 1
  }'
# Returns 409: Coin code already exists
```

## Integration

### Example: Game Reward System
```bash
# 1. Player completes quest
PLAYER_ID=123
QUEST_REWARD_GOLD=500
QUEST_REWARD_GEMS=10

# 2. Award both currencies
curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d "{
    \"user_id\": $PLAYER_ID,
    \"coin_id\": 1,
    \"amount\": $QUEST_REWARD_GOLD,
    \"description\": \"Completed Dragon Slayer Quest\"
  }"

curl -X POST http://localhost:3060/wallets/add \
  -H "Content-Type: application/json" \
  -d "{
    \"user_id\": $PLAYER_ID,
    \"coin_id\": 3,
    \"amount\": $QUEST_REWARD_GEMS,
    \"description\": \"Completed Dragon Slayer Quest\"
  }"

# 3. Check updated balances
curl http://localhost:3060/wallets/users/$PLAYER_ID
```

## See Also

- [README.md](README.md) - Complete API documentation
- [test.rest](test.rest) - Full test suite with all endpoints
