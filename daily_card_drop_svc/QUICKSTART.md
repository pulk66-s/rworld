# Daily Card Drop Service - Quick Start

## Overview
A Rust service that provides daily card drops for users. Regular users get 3 cards to choose from daily, premium users get 4 cards.

## Features
- ✅ Daily card drops with rarity-based weighting
- ✅ Premium user support (4 cards vs 3 cards)
- ✅ Persistent storage with PostgreSQL
- ✅ REST API with Axum
- ✅ Card inventory management
- ✅ Drop history tracking

## Quick Start

### 1. Setup Database
```bash
# Create the database schema
psql -U your_user -d your_database -f daily_card_drop_svc/db/init.sql
```

### 2. Run the Service
```bash
# Set database URL
export DATABASE_URL="postgres://user:password@localhost/helio"

# Run the service
cargo run --release -p daily_card_drop_svc
```

The service will start on `http://0.0.0.0:3030`

### 3. Test the API

**Get today's drop:**
```bash
curl http://localhost:3030/daily-drop/1
```

**Claim a card:**
```bash
curl -X POST http://localhost:3030/daily-drop/1/claim \
  -H "Content-Type: application/json" \
  -d '{"card_id": 5}'
```

**Get drop history:**
```bash
curl http://localhost:3030/daily-drop/1/history
```

## Card Rarity System

| Rarity    | Drop Weight | Chance |
|-----------|-------------|--------|
| Common    | 50          | ~50%   |
| Uncommon  | 30          | ~30%   |
| Rare      | 15          | ~15%   |
| Epic      | 4           | ~4%    |
| Legendary | 1           | ~1%    |

## Making Users Premium

To grant premium status (4 cards instead of 3):

```sql
INSERT INTO user_subscriptions (user_id, status, expires_at)
VALUES (1, 'active', NOW() + INTERVAL '30 days');
```

## Integration Example

```rust
use daily_card_drop_svc::{
    DailyDropService,
    PostgresDailyDropStorage,
    DailyDropGateway,
};
use sqlx::PgPool;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = PgPool::connect(&std::env::var("DATABASE_URL")?).await?;
    
    let storage = PostgresDailyDropStorage::new(pool);
    let service = DailyDropService::new(storage);
    let gateway = DailyDropGateway::new(service);
    
    let app = gateway.routes();
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3030").await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
```

## Database Tables

- **cards**: Available cards with rarity and metadata
- **daily_drops**: Record of all drops (3-4 cards per user per day)
- **user_cards**: User's card inventory
- **user_subscriptions**: Premium subscription status

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/daily-drop/:user_id` | Get or create today's drop |
| POST | `/daily-drop/:user_id/claim` | Claim a card from today's drop |
| GET | `/daily-drop/:user_id/history` | View past drops |

## Sample Cards Included

The init.sql includes 25 sample cards across all rarities:
- 3 Legendary cards (Phoenix Guardian, Fire Dragon, Thunder Dragon)
- 5 Epic cards (Ice Wizard, Shadow Assassin, etc.)
- 8 Rare cards (Forest Ranger, Storm Knight, etc.)
- 6 Uncommon cards (Healing Priest, Stone Golem, etc.)
- 3 Common cards (Swift Scout, Iron Warrior, Brave Knight, Steel Guardian)

## Notes

- Users can only claim ONE card per day
- Drops reset at midnight (UTC)
- Premium status is checked each time a drop is generated
- Card selection uses weighted random based on rarity
