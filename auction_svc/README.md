# Auction Service

A complete auction system for trading card instances with bidding functionality.

## Features

- **Create Auctions**: Sell card instances with starting price and optional buyout price
- **Place Bids**: Users can bid on active auctions
- **Automatic Buyout**: Instant purchase at buyout price
- **Bid History**: Track all bids on an auction
- **Auction Management**: Cancel auctions (if no bids), view seller/bidder history
- **Expiration Handling**: Automatically process expired auctions

## Architecture

The service follows a clean architecture pattern:
- **Domain Layer** (`auction.rs`): Core business entities and rules
- **Storage Layer** (`storage.rs`): Database abstraction and PostgreSQL implementation
- **Service Layer** (`service.rs`): Business logic and orchestration
- **Gateway Layer** (`gateway.rs`): HTTP API endpoints

## API Endpoints

### Create Auction
```http
POST /auctions
Content-Type: application/json

{
  "seller_id": 1,
  "card_instance_id": 100,
  "starting_price": 1000,
  "buyout_price": 5000,
  "duration_hours": 24
}
```

### List Active Auctions
```http
GET /auctions?limit=20&offset=0
```

### Get Auction Details
```http
GET /auctions/:auction_id
```

### Place Bid
```http
POST /auctions/:auction_id/bids
Content-Type: application/json

{
  "bidder_id": 2,
  "amount": 1500
}
```

### Cancel Auction
```http
POST /auctions/:auction_id/cancel
Content-Type: application/json

{
  "user_id": 1
}
```

### Get Seller's Auctions
```http
GET /auctions/seller/:seller_id
```

### Get Bidder's Auctions
```http
GET /auctions/bidder/:bidder_id
```

### Process Expired Auctions
```http
POST /auctions/process-expired
```

## Database Schema

### Auctions Table
- `id`: Unique auction identifier
- `card_instance_id`: The card being auctioned
- `seller_id`: Owner of the card
- `starting_price`: Initial minimum price
- `current_price`: Highest bid so far
- `buyout_price`: Optional instant purchase price
- `min_bid_increment`: Minimum amount to increase bid
- `status`: active, completed, cancelled, expired
- `start_time`: When auction began
- `end_time`: When auction ends
- `winner_id`: User who won (if completed)

### Bids Table
- `id`: Unique bid identifier
- `auction_id`: Reference to auction
- `bidder_id`: User who placed bid
- `amount`: Bid amount
- `bid_time`: When bid was placed
- `is_winner`: Whether this bid won

## Business Rules

1. **Auction Creation**
   - Starting price must be positive
   - Buyout price (if set) must be greater than starting price
   - Duration must be between 1 and 168 hours (7 days)
   - Card cannot already be in an active auction

2. **Bidding**
   - Bid must be at least `current_price + min_bid_increment`
   - Seller cannot bid on their own auction
   - Auction must be active and not expired
   - If bid meets/exceeds buyout price, auction completes immediately

3. **Cancellation**
   - Only seller can cancel
   - Can only cancel if auction has no bids
   - Can only cancel active auctions

4. **Expiration**
   - Auctions expire automatically at end_time
   - Status becomes 'completed' if there's a winner
   - Status becomes 'expired' if there are no bids

## Running the Service

### Prerequisites
- PostgreSQL database
- Rust toolchain

### Setup

1. Set database URL:
```bash
export DATABASE_URL="postgres://postgres:password@localhost/helio"
```

2. Run the service:
```bash
cargo run --bin auction_svc
```

The service will start on `http://0.0.0.0:3040`

## Integration Notes

### Card Instance Inventory

This service currently trusts the `seller_id` when creating auctions. In production, you should:

1. Verify the seller owns the card instance via `card_instance_inventory_svc`
2. Lock the card instance when auction is created (prevent transfer/use)
3. Transfer ownership when auction completes successfully
4. Unlock the card if auction is cancelled or expires

### Payment Processing

When an auction completes:

1. Charge the winner the final bid amount
2. Credit the seller (minus any fees)
3. Transfer the card instance to the winner

### Notifications

Consider sending notifications for:
- New bids on your auction
- Being outbid
- Winning an auction
- Auction expiring soon

## Testing

See `test.rest` for example API calls you can run with REST Client extension.

## Future Enhancements

- Reserve price (hidden minimum price)
- Auction extensions if bid placed near end time
- Batch operations for multiple auctions
- Search and filtering by price, card type, etc.
- Scheduled background job for processing expired auctions
- Bid increment tiers based on current price
- Dutch auctions (decreasing price over time)
