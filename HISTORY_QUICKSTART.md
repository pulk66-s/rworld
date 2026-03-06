# Quick Start: History Pattern

Get started with the history pattern in under 5 minutes!

## For Wallet Transactions

### 1. Add the history to your wallet service

```rust
use wallet_svc::{WalletTransactionHistory, WalletTransactionHistoryBuilder};
use std::sync::Arc;

struct MyWalletService {
    service: WalletService<S>,
    history: Arc<WalletTransactionHistory>,
}
```

### 2. Record transactions

```rust
// After a successful transaction
let (transaction, wallet) = service.add_coins(user_id, coin_id, 50, None).await?;

// Record in history
let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
    .from_transaction(&transaction)
    .build();

history.record_transaction(before, after, desc)?;
```

### 3. Query history

```rust
// Get last 10 transactions
let entries = history.get_history(10);

for entry in entries {
    println!("{}: {} → {} coins", 
        entry.description,
        entry.before.balance,
        entry.after.balance
    );
}
```

### 4. Undo/Redo

```rust
// Undo last transaction
if history.can_undo() {
    let previous_state = history.undo()?;
    println!("Would restore to balance: {}", previous_state.balance);
    // Implement your restoration logic here
}

// Redo
if history.can_redo() {
    let next_state = history.redo()?;
    println!("Would restore to balance: {}", next_state.balance);
}
```

## For Custom Types

### 1. Add dependency

```toml
[dependencies]
history = { path = "../history" }
```

### 2. Define your state type

```rust
use history::{History, HistoryEntry};

#[derive(Clone)]
struct MyState {
    value: i32,
    name: String,
}

let mut history = History::new(100);
```

### 3. Record changes

```rust
let before = MyState { value: 10, name: "old".into() };
let after = MyState { value: 20, name: "new".into() };

history.record(HistoryEntry::new(
    before,
    after,
    "Updated value and name".to_string()
));
```

### 4. Implement Trackable (optional)

```rust
use history::Trackable;

impl Trackable for MyState {
    fn diff_description(&self, other: &Self) -> String {
        format!("{} changed to {}", self.name, other.name)
    }
}
```

## Run Examples

```bash
# Basic history example
cargo run --example basic_usage -p history

# Snapshot-based editor
cargo run --example snapshot_editor -p history

# Wallet transaction history
cargo run --example transaction_history -p wallet_svc
```

## Run Tests

```bash
# Test history crate
cargo test -p history

# Test wallet transaction history
cargo test -p wallet_svc --lib
```

## Next Steps

- Read [history/README.md](history/README.md) for detailed documentation
- Read [wallet_svc/TRANSACTION_HISTORY.md](wallet_svc/TRANSACTION_HISTORY.md) for wallet integration
- Read [HISTORY_PATTERN_IMPLEMENTATION.md](HISTORY_PATTERN_IMPLEMENTATION.md) for complete implementation details

## Common Patterns

### Thread-Safe History

```rust
use std::sync::{Arc, RwLock};

let history = Arc::new(RwLock::new(History::new(100)));

// Clone for other threads
let h = Arc::clone(&history);
tokio::spawn(async move {
    // Use h
});
```

### With Metadata

```rust
use serde_json::json;

history.record_transaction_with_metadata(
    before,
    after,
    "Purchase".to_string(),
    json!({ "source": "web", "ip": "1.2.3.4" })
)?;
```

### Custom Size Limits

```rust
// Unlimited history
let history = History::unlimited();

// Custom limit
let history = History::new(1000);

// Per-user history with limit
let history = WalletTransactionHistory::new(500);
```
