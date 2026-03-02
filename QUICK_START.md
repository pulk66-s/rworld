# 🎯 Quick Reference - Bori with Auction System

## Start Application
```bash
# Terminal 1: Start database
cd bori && docker-compose up

# Terminal 2: Run server
cargo run --bin bori
```

Server runs on: `http://127.0.0.1:8081`

## Quick API Examples

### Create Auction
```bash
curl -X POST http://127.0.0.1:8081/auctions \
  -H "Content-Type: application/json" \
  -d '{"seller_id":1,"card_instance_id":1,"starting_price":1000,"buyout_price":5000,"duration_hours":24}'
```

### List Auctions
```bash
curl http://127.0.0.1:8081/auctions
```

### Place Bid
```bash
curl -X POST http://127.0.0.1:8081/auctions/1/bids \
  -H "Content-Type: application/json" \
  -d '{"bidder_id":2,"amount":1500}'
```

### Get Auction Details
```bash
curl http://127.0.0.1:8081/auctions/1
```

## File Locations

- **Main App**: `bori/src/main.rs`
- **Auction Service**: `auction_svc/src/`
- **Database Schema**: `bori/db/init.sql`
- **Tests**: `bori/test.rest`
- **Docs**: `BORI_INTEGRATION_COMPLETE.md`

## Build Commands

```bash
cargo check --package bori        # Check only
cargo build --package bori        # Debug build
cargo build --release -p bori     # Release build
cargo run --bin bori              # Run
```

## Key Features

✅ Create auctions (1-168 hours)
✅ Place bids (auto-validated)
✅ Instant buyout
✅ Cancel auctions (no bids only)
✅ View seller/bidder auctions
✅ Complete bid history
✅ Expired auction processing

## Business Rules

- Min bid: current_price + increment (5%)
- Sellers can't bid on own auctions
- Buyout completes auction immediately
- Can't cancel auctions with bids
- Duration: 1-168 hours

## Test Order

1. Register users (seller + bidders)
2. Create auctions
3. Place bids
4. Test buyout
5. View histories
6. Cancel auction
7. Process expired

See `bori/test.rest` for full test suite!

## Status

✅ **READY FOR USE**
- Build: Success
- Integration: Complete
- Tests: Ready
- Docs: Complete
