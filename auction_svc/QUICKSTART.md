# Auction Service Quickstart

This guide will help you quickly get the auction service up and running.

## Prerequisites

1. PostgreSQL database running
2. Rust toolchain installed
3. Database with the base schema (users table, etc.)

## Setup Steps

### 1. Configure Database

Set your database connection string:

```bash
export DATABASE_URL="postgres://postgres:password@localhost/helio"
```

### 2. Run the Service

From the project root:

```bash
cd auction_svc
cargo run
```

Or from the workspace root:

```bash
cargo run --bin auction_svc
```

The service will:
- Connect to the database
- Initialize the auction schema (tables, indexes)
- Start listening on `http://0.0.0.0:3040`

### 3. Test the Service

Use the included `test.rest` file with the REST Client extension in VS Code, or use curl:

#### Create an auction:
```bash
curl -X POST http://localhost:3040/auctions \
  -H "Content-Type: application/json" \
  -d '{
    "seller_id": 1,
    "card_instance_id": 100,
    "starting_price": 1000,
    "buyout_price": 5000,
    "duration_hours": 24
  }'
```

#### List active auctions:
```bash
curl http://localhost:3040/auctions
```

#### Place a bid:
```bash
curl -X POST http://localhost:3040/auctions/1/bids \
  -H "Content-Type: application/json" \
  -d '{
    "bidder_id": 2,
    "amount": 1500
  }'
```

#### Get auction details:
```bash
curl http://localhost:3040/auctions/1
```

## API Flow Examples

### Scenario 1: Normal Auction Flow

1. **Seller creates auction**
   ```
   POST /auctions
   - seller_id: 1
   - card_instance_id: 100
   - starting_price: 1000
   - duration_hours: 24
   ```

2. **Bidders place bids**
   ```
   POST /auctions/1/bids { bidder_id: 2, amount: 1200 }
   POST /auctions/1/bids { bidder_id: 3, amount: 1500 }
   POST /auctions/1/bids { bidder_id: 2, amount: 1800 }
   ```

3. **Auction expires**
   ```
   POST /auctions/process-expired
   - Returns completed auction with winner_id: 2
   ```

### Scenario 2: Buyout Purchase

1. **Seller creates auction with buyout**
   ```
   POST /auctions
   - starting_price: 1000
   - buyout_price: 5000
   ```

2. **Bidder uses buyout**
   ```
   POST /auctions/2/bids { bidder_id: 2, amount: 5000 }
   - Auction immediately completes
   - Status: completed
   - Winner: bidder_id 2
   ```

### Scenario 3: Cancel Auction

1. **Seller creates auction**
   ```
   POST /auctions { starting_price: 500 }
   ```

2. **No bids yet, seller changes mind**
   ```
   POST /auctions/3/cancel { user_id: 1 }
   - Status: cancelled
   ```

3. **If bids exist, cannot cancel**
   ```
   POST /auctions/1/cancel
   - ERROR: "Cannot cancel auction with active bids"
   ```

## Common Use Cases

### Browse Available Auctions
```bash
# Get first page
curl "http://localhost:3040/auctions?limit=20&offset=0"

# Get second page
curl "http://localhost:3040/auctions?limit=20&offset=20"
```

### Track Your Auctions as Seller
```bash
curl "http://localhost:3040/auctions/seller/1"
```

### Track Your Bids as Buyer
```bash
curl "http://localhost:3040/auctions/bidder/2"
```

### Monitor an Auction
```bash
# Get full details including all bids
curl "http://localhost:3040/auctions/1"
```

## Auction Rules

### Creating Auctions
- Starting price must be positive
- Buyout price (if set) must be greater than starting price
- Duration: 1-168 hours (1 hour to 7 days)
- Card cannot already be in an active auction

### Placing Bids
- Must meet minimum increment (typically 5% of current price)
- Cannot bid on your own auction
- Auction must be active and not expired
- Buyout bid completes auction immediately

### Canceling Auctions
- Only seller can cancel
- Only if no bids have been placed
- Only active auctions can be cancelled

## Background Jobs

For production, set up a cron job or scheduled task to process expired auctions:

```bash
# Every 5 minutes
*/5 * * * * curl -X POST http://localhost:3040/auctions/process-expired
```

Or use a systemd timer, Kubernetes CronJob, etc.

## Integration with Other Services

### Card Instance Inventory
- Verify seller owns card before creating auction
- Lock card instance during active auction
- Transfer to winner on completion
- Unlock if cancelled/expired without winner

### User Service
- Validate user IDs exist
- Check user balance before allowing bids
- Process payments on auction completion

### Notification Service
- Notify when outbid
- Notify when auction wins
- Notify seller when new bid placed
- Notify when auction ends

## Troubleshooting

### Database Connection Failed
```
Error: Failed to connect to database
```
- Check DATABASE_URL is set correctly
- Verify PostgreSQL is running
- Check network connectivity

### Table Does Not Exist
```
Error: relation "auctions" does not exist
```
- The service auto-creates tables on startup
- Check database user has CREATE permissions
- Manually run `db/init.sql` if needed

### Port Already in Use
```
Error: Address already in use (os error 98)
```
- Another service is using port 3040
- Kill the other process or change the port in main.rs

## Next Steps

1. Add authentication/authorization
2. Integrate with card_instance_inventory_svc
3. Add payment processing
4. Implement notifications
5. Add search and filtering
6. Set up monitoring and logging
7. Deploy to production
