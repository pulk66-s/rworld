# Bori Application with Auction System - Setup Guide

## Overview

The Bori application is now integrated with the new auction system! This unified HTTP server combines all services into a single application.

## What Was Updated

### 1. Dependencies ([Cargo.toml](Cargo.toml))
- Added `auction_svc` dependency
- Added `chrono` feature to sqlx for auction timestamp support

### 2. Main Application ([src/main.rs](src/main.rs))
- Imported `AuctionGateway`, `AuctionService`, and `PostgresAuctionStorage`
- Initialize auction service with database pool
- Pass auction gateway to unified server

### 3. HTTP Server ([src/http_server.rs](src/http_server.rs))
- Added `AuctionGateway` field to `UnifiedHttpServer`
- Merged auction routes into the main router
- All auction endpoints now available through the unified server

### 4. Database Schema ([db/init.sql](db/init.sql))
- Added `auctions` table with full constraint checking
- Added `bids` table with foreign key relationships
- Added indexes for optimal query performance
- Added trigger for automatic timestamp updates
- Integrated with existing users and card_instances tables

## Available Services

The Bori app now provides endpoints for:

1. **User Management** - User CRUD operations
2. **Authentication** - Login, register, token management
3. **Card Inventory** - Card instance inventory tracking
4. **Auctions** - Complete auction and bidding system ⭐ NEW!

## Running the Application

### Prerequisites

1. PostgreSQL database running on `localhost:5432`
2. Database named `dbname` with credentials `user:password`

### Using Docker Compose

Start the database:
```bash
cd bori
docker-compose up -d
```

This creates:
- PostgreSQL container (`bori-postgres`)
- Database initialized with all schemas
- Exposed on port 5432

### Running the Server

```bash
# From workspace root
cargo run --bin bori

# Server starts on http://127.0.0.1:8081
```

The application will:
1. Connect to the database
2. Create default admin user (if not exists)
3. Start HTTP server on port 8081
4. Expose all service endpoints

## API Endpoints

All endpoints are now available under one server:

### User Management
- `POST /users` - Create user
- `GET /users/:id` - Get user
- `PUT /users/:id` - Update user
- `DELETE /users/:id` - Delete user

### Authentication
- `POST /auth/register` - Register new user
- `POST /auth/login` - Login
- `POST /auth/logout` - Logout

### Card Inventory
- `GET /inventory/:user_id/cards` - Get user's cards
- `POST /inventory/:user_id/cards` - Add card to inventory
- `DELETE /inventory/:user_id/cards/:card_id` - Remove card

### Auctions ⭐ NEW!
- `POST /auctions` - Create new auction
- `GET /auctions` - List active auctions (paginated)
- `GET /auctions/:id` - Get auction details with bids
- `POST /auctions/:id/bids` - Place a bid
- `POST /auctions/:id/cancel` - Cancel auction
- `GET /auctions/seller/:id` - Get seller's auctions
- `GET /auctions/bidder/:id` - Get auctions user bid on
- `POST /auctions/process-expired` - Process expired auctions

## Testing the Auction System

### 1. Create an auction
```bash
curl -X POST http://127.0.0.1:8081/auctions \
  -H "Content-Type: application/json" \
  -d '{
    "seller_id": 1,
    "card_instance_id": 1,
    "starting_price": 1000,
    "buyout_price": 5000,
    "duration_hours": 24
  }'
```

### 2. List active auctions
```bash
curl http://127.0.0.1:8081/auctions?limit=20
```

### 3. Place a bid
```bash
curl -X POST http://127.0.0.1:8081/auctions/1/bids \
  -H "Content-Type: application/json" \
  -d '{
    "bidder_id": 2,
    "amount": 1500
  }'
```

### 4. View auction details
```bash
curl http://127.0.0.1:8081/auctions/1
```

## Configuration

### Environment Variables

- `BORI_ADMIN_NAME` - Default admin username (default: "admin")
- `BORI_ADMIN_EMAIL` - Default admin email (default: "admin@bori.local")
- `BORI_ADMIN_PASSWORD` - Default admin password (default: "admin")

Set before running:
```bash
export BORI_ADMIN_EMAIL="myemail@example.com"
export BORI_ADMIN_PASSWORD="securepassword"
cargo run --bin bori
```

## Database Schema

The unified database now includes:

### Core Tables
- `users` - User accounts
- `cards` - Card definitions
- `card_instances` - Individual card instances with ownership
- `card_inventories` - User inventory tracking

### Auction Tables
- `auctions` - Active and historical auctions
- `bids` - All bids placed on auctions

All relationships are properly constrained with foreign keys to maintain data integrity.

## Architecture

```
bori (Port 8081)
├── User Service
├── Auth Service
├── Card Inventory Service
└── Auction Service      ← NEW
    ├── Domain (auction.rs)
    ├── Storage (storage.rs)
    ├── Service (service.rs)
    └── Gateway (gateway.rs)
```

## Development Workflow

### Building
```bash
cargo build --package bori
```

### Running in Development
```bash
cargo run --bin bori
```

### Checking for Issues
```bash
cargo check --package bori
```

### Running Tests
```bash
cargo test --package bori
```

## Production Considerations

### 1. Database Configuration
Update the connection string in `src/main.rs`:
```rust
let db = SQLConnector::connect("postgres://user:password@localhost/dbname")
```

Or use environment variable:
```rust
let db_url = env::var("DATABASE_URL")
    .unwrap_or_else(|_| "postgres://user:password@localhost/dbname".to_string());
```

### 2. Security
- Enable HTTPS/TLS
- Add authentication middleware
- Implement rate limiting
- Add CORS configuration
- Use secure passwords for admin

### 3. Monitoring
- Add logging (env_logger, tracing)
- Set up metrics (Prometheus)
- Health check endpoints
- Error tracking (Sentry)

### 4. Background Jobs
Set up a cron job to process expired auctions:
```bash
*/5 * * * * curl -X POST http://127.0.0.1:8081/auctions/process-expired
```

### 5. Scaling
- Use connection pooling (already configured)
- Add Redis for caching active auctions
- Consider read replicas for queries
- Use load balancer for multiple instances

## Troubleshooting

### Database Connection Failed
```
Error: Failed to connect to database
```
**Solution:**
- Check PostgreSQL is running: `docker-compose ps`
- Verify connection string is correct
- Check firewall/network settings

### Port Already in Use
```
Error: Address already in use
```
**Solution:**
- Check if another instance is running: `lsof -i :8081`
- Kill the process or change the port in `main.rs`

### Schema Initialization Failed
```
Error initializing database
```
**Solution:**
- Check `db/init.sql` syntax
- Verify database user has CREATE permissions
- Manually run the SQL file if needed

## Next Steps

1. **Add Authentication Middleware**
   - Protect endpoints that require auth
   - Implement JWT validation
   - Add role-based access control

2. **Integrate Services**
   - Verify card ownership before auction creation
   - Lock cards during active auctions
   - Process payments on auction completion

3. **Add Notifications**
   - WebSocket for real-time updates
   - Email notifications
   - Push notifications

4. **Improve Observability**
   - Structured logging
   - Request tracing
   - Performance metrics

5. **Deploy**
   - Create Dockerfile
   - Set up CI/CD pipeline
   - Configure production database
   - Set up monitoring and alerting

## Build Status

✅ **Successfully compiled!**

```
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.47s
```

All services are integrated and ready to use!
