# Daily Card Drop Service

A daily reward system that drops cards for users to choose from.

## Features

- **Daily Card Drops**: Users receive 3 cards per day (4 for premium users)
- **Rarity System**: Cards have different rarities (Common, Uncommon, Rare, Epic, Legendary)
- **Weighted Random Selection**: Cards are randomly selected based on rarity weights
- **Premium Support**: Premium users get an extra card choice
- **Drop History**: Track past drops and choices
- **Inventory Integration**: Chosen cards are automatically added to user inventory

## API Endpoints

### Get Today's Drop
```
GET /daily-drop/:user_id
```
Returns today's available cards for the user. If no drop exists yet, generates a new one.

**Response:**
```json
{
  "status": "success",
  "data": {
    "drop_id": 123,
    "cards": [
      {
        "id": 1,
        "name": "Fire Dragon",
        "description": "A powerful dragon that breathes fire",
        "rarity": "legendary",
        "image_url": null
      },
      ...
    ],
    "drop_date": "2026-02-26T10:00:00Z",
    "already_claimed": false
  }
}
```

### Claim a Card
```
POST /daily-drop/:user_id/claim
Content-Type: application/json

{
  "card_id": 1
}
```
Claims the chosen card from today's drop and adds it to the user's inventory.

**Response:**
```json
{
  "status": "success",
  "data": {
    "id": 1,
    "name": "Fire Dragon",
    "description": "A powerful dragon that breathes fire",
    "rarity": "legendary",
    "image_url": null
  }
}
```

### Get Drop History
```
GET /daily-drop/:user_id/history
```
Returns the last 30 days of drop history for the user.

**Response:**
```json
{
  "status": "success",
  "data": [
    {
      "id": 123,
      "user_id": 1,
      "drop_date": "2026-02-26T10:00:00Z",
      "card_ids": [1, 5, 12],
      "chosen_card_id": 1,
      "claimed": true
    },
    ...
  ]
}
```

## Database Schema

The service uses the following tables:

- **cards**: All available cards with rarity and metadata
- **daily_drops**: Record of all card drops for users
- **user_cards**: User's card collection/inventory
- **user_subscriptions**: Premium subscription status

See [db/init.sql](db/init.sql) for the complete schema.

## Rarity System

Cards have different drop rates based on rarity:

| Rarity    | Drop Weight | Relative Chance |
|-----------|-------------|-----------------|
| Common    | 50          | ~50%            |
| Uncommon  | 30          | ~30%            |
| Rare      | 15          | ~15%            |
| Epic      | 4           | ~4%             |
| Legendary | 1           | ~1%             |

## Premium Users

Users with an active subscription in the `user_subscriptions` table receive 4 card choices instead of 3.

To make a user premium, insert a record:
```sql
INSERT INTO user_subscriptions (user_id, status, expires_at)
VALUES (1, 'active', NOW() + INTERVAL '30 days');
```

## Usage Example

```rust
use daily_card_drop_svc::{
    DailyDropService, 
    PostgresDailyDropStorage,
    DailyDropGateway,
};
use sqlx::PgPool;

#[tokio::main]
async fn main() {
    let pool = PgPool::connect("postgres://...").await.unwrap();
    
    let storage = PostgresDailyDropStorage::new(pool);
    let service = DailyDropService::new(storage);
    let gateway = DailyDropGateway::new(service);
    
    let app = gateway.routes();
    
    // Run with axum...
}
```

## Setup

1. Run the database initialization script:
```bash
psql -U your_user -d your_database -f daily_card_drop_svc/db/init.sql
```

2. Build the service:
```bash
cargo build -p daily_card_drop_svc
```

3. Integrate into your application by mounting the gateway routes.
