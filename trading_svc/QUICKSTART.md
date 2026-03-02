# Trading Service Quick Start

## Setup

1. **Create database**:
```bash
createdb trading_db
```

2. **Initialize schema**:
```bash
psql -d trading_db -f db/init.sql
```

3. **Set environment variable**:
```bash
export DATABASE_URL="postgres://postgres:postgres@localhost:5432/trading_db"
```

4. **Run the service**:
```bash
cargo run
```

The service will start on `http://localhost:8085`.

## Example Usage

### Create a Trade Offer

User 1 offers cards [101, 102] for User 2's cards [201, 202]:

```bash
curl -X POST http://localhost:8085/trades \
  -H "Content-Type: application/json" \
  -d '{
    "initiator_id": 1,
    "recipient_id": 2,
    "initiator_cards": [101, 102],
    "recipient_cards": [201, 202],
    "message": "Would love to trade for these cards!"
  }'
```

### User 2 Proposes Counter-Offer

```bash
curl -X POST http://localhost:8085/trades/1/counter-offer \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 2,
    "initiator_cards": [101, 102],
    "recipient_cards": [203, 204],
    "message": "How about these cards instead?"
  }'
```

### User 1 Approves Counter-Offer

```bash
curl -X POST http://localhost:8085/trades/1/approve \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1
  }'
```

### Execute the Trade

Once both parties have approved:

```bash
curl -X POST http://localhost:8085/trades/1/execute
```

### Check Pending Trades

Get trades awaiting your action:

```bash
curl http://localhost:8085/users/2/trades/pending
```

## Trade Workflow

```
1. User A creates offer → Status: Pending (A approved, B not approved)
2. User B counter-offers → Status: CounterOffered (B approved, A not approved)
3. User A approves      → Status: Approved (both approved)
4. Execute trade        → Status: Completed
```

At any point, either user can:
- **Counter-offer**: Propose different terms (resets approvals)
- **Reject**: End the negotiation
- **Cancel**: Initiator can cancel before both approve
