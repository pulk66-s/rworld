# Card Management HTTP API

## Overview
Card management REST API has been successfully added to the bori unified server. The API provides full CRUD operations for base cards in the trading card game system.

## Integration Summary

### Files Created
- **card_svc/src/gateway.rs**: HTTP gateway with 6 REST endpoints

### Files Modified
- **card_svc/src/lib.rs**: Export CardGateway
- **card_svc/src/storage.rs**: Added find_all(), find_one_by_name(), update_one()
- **card_svc/Cargo.toml**: Added axum and tokio dependencies
- **bori/Cargo.toml**: Added card service dependency
- **bori/src/main.rs**: Initialize CardGateway
- **bori/src/http_server.rs**: Merge card routes into unified router
- **card_management.rest**: Updated with card CRUD examples

## Available Endpoints

Base URL: `http://127.0.0.1:8081`

### Card Operations

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/cards` | Create a new card |
| GET | `/cards` | List all cards |
| GET | `/cards/{id}` | Get card by ID |
| GET | `/cards/name/{name}` | Get card by name |
| PUT | `/cards/{id}` | Update card (description, rarity, image) |
| DELETE | `/cards/{id}` | Delete card |

### Request/Response Examples

#### Create Card
```bash
POST /cards
Content-Type: application/json

{
  "name": "Fire Dragon",
  "description": "A powerful dragon that breathes fire",
  "rarity": "legendary",
  "image_url": "https://example.com/fire-dragon.png"
}
```

**Response (201 Created):**
```json
{
  "id": 1,
  "name": "Fire Dragon",
  "description": "A powerful dragon that breathes fire",
  "rarity": "legendary",
  "image_url": "https://example.com/fire-dragon.png"
}
```

#### List All Cards
```bash
GET /cards
```

**Response (200 OK):**
```json
[
  {
    "id": 1,
    "name": "Fire Dragon",
    "description": "A powerful dragon that breathes fire",
    "rarity": "legendary",
    "image_url": "https://example.com/fire-dragon.png"
  },
  {
    "id": 2,
    "name": "Forest Goblin",
    "description": "A small creature from the woods",
    "rarity": "common",
    "image_url": null
  }
]
```

#### Get Card by ID
```bash
GET /cards/1
```

#### Get Card by Name
```bash
GET /cards/name/Fire%20Dragon
```

#### Update Card
```bash
PUT /cards/1
Content-Type: application/json

{
  "description": "An ancient dragon with mastery over flames",
  "rarity": "legendary",
  "image_url": "https://example.com/fire-dragon-lord.png"
}
```

**Note:** Card names cannot be changed (implements NamedEntity trait)

#### Delete Card
```bash
DELETE /cards/1
```

**Response:** 204 No Content

## Card Rarity Values

The following rarity values are accepted:
- `common` - Most common cards
- `uncommon` - Slightly rare cards
- `rare` - Rare cards
- `epic` - Very rare cards
- `legendary` - Extremely rare cards

## Error Handling

All endpoints return error responses in the following format:

```json
{
  "error": "Error message description"
}
```

Common errors:
- Invalid rarity value
- Card not found
- Database errors

## Testing

Use the provided `card_management.rest` file with the REST Client extension in VS Code to test all endpoints. The file includes:
- Complete card CRUD examples
- Card inventory operations
- Auction system integration
- Full workflow examples

## Running the Server

```bash
cd bori
cargo run
```

Server will start on `http://127.0.0.1:8081`

## Architecture

```
Client Request
    ↓
CardGateway (HTTP Layer)
    ↓
CardStorage (Database Layer)
    ↓
PostgreSQL Database
```

## Database Schema

```sql
CREATE TABLE cards (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    rarity TEXT NOT NULL DEFAULT 'common',
    image_url TEXT
);
```

## Next Steps

To extend the card system:
1. **Card Instances**: Integrate card_instance_svc for owned card instances with conditions
2. **Burning/Upgrading**: Add HTTP endpoints for burning cards and upgrading conditions
3. **Tags**: Add HTTP endpoints for tagging and categorizing cards
4. **Search/Filter**: Add query parameters to filter cards by rarity, name patterns, etc.

## Status

✅ **Complete and Running**
- Server listening on port 8081
- All 6 card endpoints functional
- Integrated into bori unified server alongside:
  - User management
  - Authentication
  - Card inventory
  - Auction system
