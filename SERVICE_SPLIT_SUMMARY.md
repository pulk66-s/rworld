# Service Split Summary

## Overview
Successfully split the combined `daily_card_drop_svc` into two separate, independent services:
1. **daily_card_drop_svc** - Daily card drop functionality
2. **album_svc** - Card album management and rendering

## Changes Made

### 1. Card Entity Moved to Common Crate
- **File**: [common/src/card.rs](common/src/card.rs)
- **Reason**: Both services need access to the Card entity
- **Content**: Card struct, CardRarity enum, and related methods
- **Updated**: [common/src/lib.rs](common/src/lib.rs) to export card module

### 2. Created New Album Service
**Directory**: [album_svc/](album_svc/)

**Files Created**:
- [Cargo.toml](album_svc/Cargo.toml) - Dependencies: common, axum, sqlx, image, imageproc, ab_glyph
- [src/album.rs](album_svc/src/album.rs) - Album entities and request/response models
- [src/album_storage.rs](album_svc/src/album_storage.rs) - PostgreSQL storage layer
- [src/album_service.rs](album_svc/src/album_service.rs) - Business logic
- [src/album_gateway.rs](album_svc/src/album_gateway.rs) - REST API endpoints
- [src/album_renderer.rs](album_svc/src/album_renderer.rs) - PNG image generation
- [src/lib.rs](album_svc/src/lib.rs) - Module exports
- [src/main.rs](album_svc/src/main.rs) - Standalone server (port 3031)
- [assets/fonts/DejaVuSans.ttf](album_svc/assets/fonts/DejaVuSans.ttf) - Font for rendering

**Key Changes from Original**:
- All imports updated to use `common::Card` instead of `crate::Card`
- Standalone server on port 3031 (vs 3030 for daily drops)
- Independent database connection pool

### 3. Updated Daily Card Drop Service
**Directory**: [daily_card_drop_svc/](daily_card_drop_svc/)

**Files Removed**:
- ~~card.rs~~ (moved to common)
- ~~album.rs~~ (moved to album_svc)
- ~~album_storage.rs~~ (moved to album_svc)
- ~~album_service.rs~~ (moved to album_svc)
- ~~album_gateway.rs~~ (moved to album_svc)
- ~~album_renderer.rs~~ (moved to album_svc)

**Files Updated**:
- [src/lib.rs](daily_card_drop_svc/src/lib.rs) - Removed album module exports
- [src/main.rs](daily_card_drop_svc/src/main.rs) - Removed album service initialization and route merging
- [src/daily_drop.rs](daily_card_drop_svc/src/daily_drop.rs) - Changed `crate::Card` to `common::Card`
- [src/storage.rs](daily_card_drop_svc/src/storage.rs) - Import `common::Card`
- [src/service.rs](daily_card_drop_svc/src/service.rs) - Import `common::Card`
- [src/gateway.rs](daily_card_drop_svc/src/gateway.rs) - Import `common::Card`
- [Cargo.toml](daily_card_drop_svc/Cargo.toml) - Removed image, imageproc, ab_glyph dependencies

### 4. Workspace Configuration
- [Cargo.toml](Cargo.toml) - Added `album_svc` to workspace members

## Architecture After Split

```
helio-world/
├── common/
│   └── src/
│       ├── card.rs         ✨ NEW - Shared Card entity
│       └── lib.rs          📝 Updated
│
├── daily_card_drop_svc/    🔹 Daily drops only
│   ├── Cargo.toml          📝 Reduced dependencies
│   ├── src/
│   │   ├── daily_drop.rs   📝 Uses common::Card
│   │   ├── storage.rs      📝 Uses common::Card
│   │   ├── service.rs      📝 Uses common::Card
│   │   ├── gateway.rs      📝 Uses common::Card
│   │   ├── lib.rs          📝 Removed album exports
│   │   └── main.rs         📝 Port 3030, drops only
│   └── db/
│       ├── init.sql
│       └── albums_schema.sql (still present, shared DB)
│
└── album_svc/              ✨ NEW - Albums only
    ├── Cargo.toml          ✨ Image rendering deps
    ├── src/
    │   ├── album.rs        ✨ Uses common::Card
    │   ├── album_storage.rs
    │   ├── album_service.rs
    │   ├── album_gateway.rs
    │   ├── album_renderer.rs
    │   ├── lib.rs
    │   └── main.rs         ✨ Port 3031, albums only
    └── assets/
        └── fonts/
            └── DejaVuSans.ttf
```

## Service Endpoints

### Daily Card Drop Service (Port 3030)
```
GET  /daily-drop/:user_id          - Get today's drop
POST /daily-drop/:user_id/claim    - Claim a card
GET  /daily-drop/:user_id/history  - Drop history
```

### Album Service (Port 3031)
```
POST   /albums/:user_id                         - Create album
GET    /albums/:user_id                         - List albums
GET    /albums/:user_id/:album_id               - Get album details
PUT    /albums/:user_id/:album_id               - Update album
DELETE /albums/:user_id/:album_id               - Delete album
POST   /albums/:user_id/:album_id/cards         - Add card to album
DELETE /albums/:user_id/:album_id/cards/:slot   - Remove card from album
GET    /albums/:user_id/:album_id/render        - Render album as PNG
```

## Database Structure

Both services share the same PostgreSQL database but operate on different tables:

**Shared**:
- `cards` - Card definitions (used by both services)
- `user_cards` - User's card inventory (written by drops, read by albums)

**Daily Drop Service**:
- `daily_drops` - Drop records
- `user_subscriptions` - Premium status

**Album Service**:
- `albums` - Album definitions
- `album_cards` - Cards in albums

## Running the Services

### Prerequisites
```bash
# Run database migrations
psql -U postgres -d helio -f daily_card_drop_svc/db/init.sql
psql -U postgres -d helio -f daily_card_drop_svc/db/albums_schema.sql

# Set database URL
export DATABASE_URL="postgres://postgres:password@localhost/helio"
```

### Option 1: Run Both Services
```bash
# Terminal 1 - Daily Drops
cargo run --release -p daily_card_drop_svc

# Terminal 2 - Albums
cargo run --release -p album_svc
```

### Option 2: Run Individual Services
```bash
# Only daily drops
cargo run --release -p daily_card_drop_svc

# Only albums
cargo run --release -p album_svc
```

## Build Status

✅ **common**: Compiles successfully  
✅ **daily_card_drop_svc**: Compiles with 4 warnings (async trait warnings)  
✅ **album_svc**: Compiles with 7 warnings (async trait warnings)  

Both services build successfully in release mode.

## Benefits of Split

1. **Independent Deployment**: Services can be deployed, scaled, and updated independently
2. **Separation of Concerns**: Each service has a single, clear responsibility
3. **Reduced Dependencies**: Daily drop service no longer needs image rendering libraries
4. **Better Resource Management**: Can allocate resources differently per service
5. **Easier Maintenance**: Smaller, focused codebases are easier to understand and modify
6. **Flexible Scaling**: Album rendering (CPU-intensive) can scale separately from drops

## Testing

```bash
# Test daily drops
curl http://localhost:3030/daily-drop/1

# Test albums
curl http://localhost:3031/albums/1

# Render album
curl "http://localhost:3031/albums/1/1/render?width=1200" > album.png
```

## Migration Notes

**No Breaking Changes for Database**:
- Both services can run against the same database
- No schema changes required
- Services are backwards compatible

**Breaking Changes for Deployment**:
- Must now run two separate processes
- Two different ports (3030 and 3031)
- May need to update load balancer/proxy configuration
- Consider container orchestration (Docker Compose, Kubernetes) for managing both services

## Next Steps (Optional)

1. **Configuration**: Add config files for port, database URL, etc.
2. **Service Discovery**: If running in microservices environment
3. **Shared Authentication**: Extract auth logic to common or separate service
4. **API Gateway**: Consider putting both services behind a unified gateway
5. **Monitoring**: Add service-specific health checks and metrics
6. **CI/CD**: Update pipelines to build and deploy both services
7. **Documentation**: Update API documentation to reflect two separate services
