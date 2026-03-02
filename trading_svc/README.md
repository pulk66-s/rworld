# Trading Service

A service for managing peer-to-peer card trading with negotiation support.

## Features

- **Trade Creation**: Users can offer cards to other users
- **Negotiation Flow**: Both parties can propose counter-offers until agreement
- **Dual Approval**: Both parties must approve before trade execution
- **Trade States**: Pending, Counter-offered, Approved, Rejected, Cancelled, Completed
- **Trade History**: Track all past trades

## Trade Flow

1. **Initiate**: User A creates a trade offer to User B
   - User A specifies which cards they offer and which they want
   - User A is automatically marked as approving their own offer
   - State: `Pending`

2. **Respond**: User B can either:
   - **Approve**: Accept the offer (both approved → state becomes `Approved`)
   - **Counter-offer**: Propose different cards (state becomes `CounterOffered`, approvals reset)
   - **Reject**: Decline the trade (state becomes `Rejected`)

3. **Negotiate**: Either party can continue making counter-offers
   - Each counter-offer auto-approves for the proposer
   - The other party must approve the new terms
   - Trade remains in negotiation until both approve

4. **Execute**: When both parties approve:
   - State becomes `Approved`
   - Call execute endpoint to transfer items
   - State becomes `Completed`

## API Endpoints

### Create Trade
```http
POST /trades
```
Creates a new trade offer.

**Request:**
```json
{
  "initiator_id": 1,
  "recipient_id": 2,
  "initiator_cards": [101, 102],
  "recipient_cards": [201, 202],
  "message": "Optional message"
}
```

### Approve Trade
```http
POST /trades/:trade_id/approve
```
Approve the current trade state.

**Request:**
```json
{
  "user_id": 1
}
```

### Counter-Offer
```http
POST /trades/:trade_id/counter-offer
```
Propose changes to the trade terms.

**Request:**
```json
{
  "user_id": 2,
  "initiator_cards": [101],
  "recipient_cards": [203],
  "message": "Counter proposal"
}
```

### Reject Trade
```http
POST /trades/:trade_id/reject
```
Reject the trade.

**Request:**
```json
{
  "user_id": 2
}
```

### Cancel Trade
```http
POST /trades/:trade_id/cancel
```
Cancel the trade (initiator only).

**Request:**
```json
{
  "user_id": 1
}
```

### Execute Trade
```http
POST /trades/:trade_id/execute
```
Execute an approved trade (transfers items).

### Get Trade
```http
GET /trades/:trade_id
```
Get trade details.

### Get User Trades
```http
GET /users/:user_id/trades
```
Get all trades for a user.

### Get Pending Trades
```http
GET /users/:user_id/trades/pending
```
Get trades awaiting the user's action.

### Get Trade History
```http
GET /users/:user_id/trades/history
```
Get completed, rejected, and cancelled trades.

## Database Setup

1. Create a PostgreSQL database:
```sql
CREATE DATABASE trading_db;
```

2. Run the initialization script:
```bash
psql -U postgres -d trading_db -f db/init.sql
```

3. Set the database URL:
```bash
export DATABASE_URL="postgres://postgres:postgres@localhost:5432/trading_db"
```

## Running the Service

```bash
cd trading_svc
cargo run
```

The service will start on `http://localhost:8085`.

## Testing

Use the provided `test.rest` file with the REST Client extension in VS Code or any HTTP client.

## Trade States

- **Pending**: Initial offer awaiting recipient response
- **CounterOffered**: Recipient proposed changes, awaiting initiator response
- **Approved**: Both parties approved, ready for execution
- **Rejected**: One party rejected the trade
- **Cancelled**: Initiator cancelled before approval
- **Completed**: Trade executed and items transferred

## Business Rules

- Users cannot trade with themselves
- At least one card must be offered by either party
- Maximum 5 active trades between any two users
- Only the initiator can cancel a trade
- Both parties must approve before execution
- Counter-offers reset approval status except for the proposer

## TODO / Future Enhancements

- [ ] Integrate with inventory service to verify card ownership
- [ ] Implement actual item transfer logic in execute_trade
- [ ] Add authentication middleware for secure user identification
- [ ] Add trade expiration (auto-reject after X days)
- [ ] Add webhooks/notifications for trade events
- [ ] Support trading other item types (frames, items, etc.)
- [ ] Add trade value calculation/fairness indicators
- [ ] Rate limiting for trade creation
- [ ] Add trade comments/chat history
