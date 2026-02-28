# Quick Start Guide - Split Services

## Services Overview

| Service | Port | Purpose |
|---------|------|---------|
| daily_card_drop_svc | 3030 | Daily card drops & claiming |
| album_svc | 3031 | Card album management & rendering |

## Quick Start

### 1. Database Setup (One Time)
```bash
export DATABASE_URL="postgres://postgres:password@localhost/helio"
psql -U postgres -d helio -f daily_card_drop_svc/db/init.sql
psql -U postgres -d helio -f daily_card_drop_svc/db/albums_schema.sql
```

### 2. Build Services
```bash
# Build both services
cargo build --release -p daily_card_drop_svc -p album_svc

# Or build individually
cargo build --release -p daily_card_drop_svc
cargo build --release -p album_svc
```

### 3. Run Services

**Option A: Both Services in Separate Terminals**
```bash
# Terminal 1
cargo run --release -p daily_card_drop_svc

# Terminal 2  
cargo run --release -p album_svc
```

**Option B: Using Screen/Tmux**
```bash
screen -S daily-drops
cargo run --release -p daily_card_drop_svc
# Ctrl+A, D to detach

screen -S albums
cargo run --release -p album_svc
# Ctrl+A, D to detach
```

**Option C: Background Processes**
```bash
DATABASE_URL="postgres://..." cargo run --release -p daily_card_drop_svc > drops.log 2>&1 &
DATABASE_URL="postgres://..." cargo run --release -p album_svc > albums.log 2>&1 &
```

## API Quick Reference

### Daily Drops (Port 3030)

**Get Today's Drop**
```bash
curl http://localhost:3030/daily-drop/1
```

**Claim a Card**
```bash
curl -X POST http://localhost:3030/daily-drop/1/claim \
  -H "Content-Type: application/json" \
  -d '{"card_id": 5}'
```

**Get History**
```bash
curl http://localhost:3030/daily-drop/1/history
```

### Albums (Port 3031)

**Create Album**
```bash
curl -X POST http://localhost:3031/albums/1 \
  -H "Content-Type: application/json" \
  -d '{
    "name": "My Collection",
    "description": "Rare cards",
    "max_slots": 12
  }'
```

**List User's Albums**
```bash
curl http://localhost:3031/albums/1
```

**Get Album Details**
```bash
curl http://localhost:3031/albums/1/1
```

**Add Card to Album**
```bash
curl -X POST http://localhost:3031/albums/1/1/cards \
  -H "Content-Type: application/json" \
  -d '{"card_id": 5, "slot_position": 0}'
```

**Render Album as Image**
```bash
curl "http://localhost:3031/albums/1/1/render?width=1200&height=800" > my_album.png
```

## Development Tips

### Working on Daily Drops Only
```bash
# Make changes to daily_card_drop_svc
cd daily_card_drop_svc

# Fast rebuild and run
cargo watch -x 'run'
# or
cargo run -p daily_card_drop_svc
```

### Working on Albums Only
```bash
# Make changes to album_svc
cd album_svc

# Fast rebuild and run
cargo watch -x 'run'
# or
cargo run -p album_svc
```

### Building Both After Changes to Common
```bash
# Common crate affects both services
cargo build -p common -p daily_card_drop_svc -p album_svc
```

## Troubleshooting

### Port Already in Use
```bash
# Find process using port
lsof -i :3030
lsof -i :3031

# Kill process
kill -9 <PID>
```

### Database Connection Issues
```bash
# Check DATABASE_URL
echo $DATABASE_URL

# Test connection
psql "$DATABASE_URL" -c "SELECT 1"

# Set for current session
export DATABASE_URL="postgres://postgres:password@localhost/helio"
```

### Services Not Finding Each Other
The services are **independent** - they don't communicate directly. They both read/write to the same database:
- Daily drops write to `user_cards`
- Albums read from `user_cards`

### Font Not Found (Album Service)
```bash
# Check font file exists
ls album_svc/assets/fonts/DejaVuSans.ttf

# If missing, copy from daily_card_drop_svc
cp daily_card_drop_svc/assets/fonts/DejaVuSans.ttf album_svc/assets/fonts/
```

## Common Workflows

### Full User Flow
```bash
# 1. User gets daily drop
curl http://localhost:3030/daily-drop/1

# 2. User claims a card (e.g., card_id=5)
curl -X POST http://localhost:3030/daily-drop/1/claim \
  -H "Content-Type: application/json" \
  -d '{"card_id": 5}'

# 3. User creates an album
curl -X POST http://localhost:3031/albums/1 \
  -H "Content-Type: application/json" \
  -d '{"name": "Collection", "max_slots": 8}'

# 4. User adds claimed card to album
curl -X POST http://localhost:3031/albums/1/1/cards \
  -H "Content-Type: application/json" \
  -d '{"card_id": 5, "slot_position": 0}'

# 5. User renders album
curl "http://localhost:3031/albums/1/1/render" > collection.png
```

### Testing with Premium User
Premium users get 4 cards instead of 3 in daily drops.

**Add Premium Status**:
```sql
INSERT INTO user_subscriptions (user_id, subscription_type, start_date, end_date)
VALUES (1, 'premium', NOW(), NOW() + INTERVAL '30 days');
```

**Test Premium Drop**:
```bash
curl http://localhost:3030/daily-drop/1
# Should show 4 cards instead of 3
```

## Monitoring

### Check Service Health
```bash
# Check if services are running
ps aux | grep daily_card_drop_svc
ps aux | grep album_svc

# Check ports are listening
netstat -tulpn | grep 3030
netstat -tulpn | grep 3031
```

### View Logs
```bash
# If running in foreground, watch terminal output
# If running in background:
tail -f drops.log
tail -f albums.log
```

## Stopping Services

```bash
# If in foreground: Ctrl+C

# If in background:
pkill -f daily_card_drop_svc
pkill -f album_svc

# Or find specific PID:
ps aux | grep daily_card_drop_svc
kill <PID>
```

## Docker Compose (Optional)

Create `docker-compose.yml`:
```yaml
version: '3.8'
services:
  daily-drops:
    build: ./daily_card_drop_svc
    ports:
      - "3030:3030"
    environment:
      DATABASE_URL: postgres://postgres:password@db:5432/helio
    depends_on:
      - db
  
  albums:
    build: ./album_svc
    ports:
      - "3031:3031"
    environment:
      DATABASE_URL: postgres://postgres:password@db:5432/helio
    depends_on:
      - db
  
  db:
    image: postgres:15
    environment:
      POSTGRES_PASSWORD: password
      POSTGRES_DB: helio
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./daily_card_drop_svc/db:/docker-entrypoint-initdb.d

volumes:
  postgres_data:
```

Run:
```bash
docker-compose up -d
```
