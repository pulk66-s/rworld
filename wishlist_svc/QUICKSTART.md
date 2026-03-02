# Wishlist Service Quick Start

## Setup

1. **Create wishlist table** in your existing bori database:
```bash
psql -d dbname -f wishlist_svc/db/init.sql
```

2. **Run bori** (wishlist already integrated):
```bash
cd bori
cargo run
```

All wishlist endpoints are available at `http://localhost:8081`.

## Example Usage

### Add Card to Wishlist

```bash
curl -X POST http://localhost:8081/wishlist \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "card_id": 42,
    "priority": "high",
    "notes": "Need for dragon deck"
  }'
```

### Get User's Wishlist

```bash
curl http://localhost:8081/users/1/wishlist
```

### Get High Priority Items

```bash
curl http://localhost:8081/users/1/wishlist/priority/high
```

### Search Wishlist

```bash
curl "http://localhost:8081/users/1/wishlist/search?q=dragon"
```

### Update Item Priority

```bash
curl -X PUT http://localhost:8081/wishlist/1 \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "priority": "medium",
    "notes": "Updated notes"
  }'
```

### Check if Card is on Wishlist

```bash
curl http://localhost:8081/users/1/wishlist/check/42
```

### Get Wishlist Statistics

```bash
curl http://localhost:8081/users/1/wishlist/stats
```

### Remove from Wishlist

```bash
curl -X DELETE http://localhost:8081/wishlist/1 \
  -H "Content-Type: application/json" \
  -d '{"user_id": 1}'
```

## Priority Levels

- **high**: Must-have cards
- **medium**: Want to acquire soon
- **low**: Nice to have eventually

Items are automatically sorted by priority (high → medium → low), then by date added.
