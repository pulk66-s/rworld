# Wishlist Service

A service for managing user wishlists of cards they want to acquire.

## Features

- **Add/Remove Cards**: Users can add cards to their wishlist and remove them
- **Priority Levels**: Set priority (low, medium, high) for each wishlist item
- **Notes**: Add personal notes about why you want a card
- **Search**: Search your wishlist by card name
- **Statistics**: View wishlist stats by priority
- **Duplicate Prevention**: Can't add the same card twice

## API Endpoints

### Add to Wishlist
```http
POST /wishlist
```
Add a card to user's wishlist.

**Request:**
```json
{
  "user_id": 1,
  "card_id": 42,
  "priority": "high",
  "notes": "Need for my dragon deck"
}
```

### Get User Wishlist
```http
GET /users/:user_id/wishlist
```
Get all wishlist items, ordered by priority then date.

### Get by Priority
```http
GET /users/:user_id/wishlist/priority/:priority
```
Get wishlist items of specific priority (low, medium, high).

### Update Wishlist Item
```http
PUT /wishlist/:item_id
```
Update priority and/or notes.

**Request:**
```json
{
  "user_id": 1,
  "priority": "medium",
  "notes": "Updated notes"
}
```

### Remove from Wishlist
```http
DELETE /wishlist/:item_id
```

**Request:**
```json
{
  "user_id": 1
}
```

### Check if on Wishlist
```http
GET /users/:user_id/wishlist/check/:card_id
```
Returns true/false if card is on user's wishlist.

### Search Wishlist
```http
GET /users/:user_id/wishlist/search?q=dragon
```
Search wishlist by card name.

### Get Statistics
```http
GET /users/:user_id/wishlist/stats
```
Returns:
```json
{
  "total_items": 15,
  "high_priority": 5,
  "medium_priority": 7,
  "low_priority": 3
}
```

## Database Setup

1. Create database:
```bash
createdb wishlist_db
```

2. Initialize schema:
```bash
psql -d wishlist_db -f db/init.sql
```

3. Set environment:
```bash
export DATABASE_URL="postgres://postgres:postgres@localhost:5432/wishlist_db"
```

## Running

```bash
cargo run
```

Service runs on `http://localhost:8086`.

## Integration with Cards

The wishlist service references cards from the card service. When integrated into bori, it joins with the cards table to provide card details alongside wishlist information.
