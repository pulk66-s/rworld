# History Pattern Crate

A generic, reusable implementation of the history design pattern (also known as the memento pattern) for Rust applications. This crate provides undo/redo functionality, state change tracking, and action logging.

## Features

- **Generic History Tracking**: Track changes for any type that implements `Clone`
- **Three Tracking Modes**:
  - **Delta-based History**: Track state changes with undo/redo (before/after states)
  - **Snapshot-based History**: Store complete state snapshots with undo/redo
  - **Action History**: Log independent events/actions without undo/redo (transaction logs, audit trails)
- **Undo/Redo Support**: Full undo and redo capability with configurable stack sizes (History and SnapshotHistory)
- **Event Logging**: Track independent actions chronologically without state changes (ActionHistory)
- **Metadata Support**: Attach custom metadata to history entries
- **Thread-safe**: Designed to work with `Arc<RwLock<>>` for concurrent access
- **Timestamps**: Automatic timestamp tracking for all changes
- **Configurable Limits**: Set maximum history size to control memory usage

## Usage

### Basic History Tracking

```rust
use history::{History, HistoryEntry};

// Create a new history tracker with max 100 entries
let mut history = History::<i32>::new(100);

// Record changes
history.record(HistoryEntry::new(0, 10, "Added 10".to_string()));
history.record(HistoryEntry::new(10, 20, "Added 10 more".to_string()));

// Check if undo/redo is available
assert!(history.can_undo());
assert!(!history.can_redo());

// Undo the last change
let entry = history.undo().unwrap();
println!("Undoing: {} (before: {}, after: {})", 
    entry.description, entry.before, entry.after);

// Redo the change
let entry = history.redo().unwrap();
println!("Redoing: {}", entry.description);
```

### Action History (Event Logging)

For tracking independent actions like bank transactions, audit logs, or user events:

```rust
use history::{Action, ActionHistory};

#[derive(Clone)]
struct BankTransaction {
    amount: i64,
    account: String,
}

// Create an action history
let mut transaction_log = ActionHistory::new(1000);

// Record independent actions (no undo/redo)
transaction_log.record(Action::new(
    BankTransaction { amount: 1000, account: "savings".to_string() },
    "Initial deposit".to_string(),
));

transaction_log.record(Action::new(
    BankTransaction { amount: -50, account: "savings".to_string() },
    "ATM withdrawal".to_string(),
));

// Query the log
println!("Total transactions: {}", transaction_log.count());

// Filter actions
let deposits = transaction_log.filter(|a| a.data.amount > 0);

// Get recent actions
let recent = transaction_log.last_n(10);

// Time-based queries
use chrono::{Utc, Duration};
let today = transaction_log.range(
    Utc::now() - Duration::days(1), 
    Utc::now()
);
```

### Snapshot History

For cases where you want to store complete state snapshots:

```rust
use history::SnapshotHistory;

#[derive(Clone)]
struct AppState {
    counter: i32,
    name: String,
}

let initial_state = AppState {
    counter: 0,
    name: "Initial".to_string(),
};

let mut history = SnapshotHistory::new(initial_state, 50);

// Take snapshots
history.snapshot(
    AppState { counter: 10, name: "First".to_string() },
    "Incremented counter".to_string()
);

// Navigate through history
let previous = history.undo().unwrap();
let next = history.redo().unwrap();
```

### Custom Trackable Types

Implement the `Trackable` trait for better diff descriptions:

```rust
use history::Trackable;

#[derive(Clone)]
struct Document {
    title: String,
    content: String,
}

impl Trackable for Document {
    fn diff_description(&self, other: &Self) -> String {
        if self.title != other.title {
            formDelta-based tracker with undo/redo stacks for state changes
2. **HistoryEntry**: Represents a single state change with before/after states
3. **ActionHistory**: Event log for independent actions without undo/redo
4. **Action**: Represents a single independent action/event
5. **SnapshotHistory**: Snapshot-based tracker with undo/redo using full state copies
6. **Trackable**: Trait for types that can provide meaningful diff descriptions

### When to Use Each

- **History (Delta)**: Use for tracking state changes with undo/redo (e.g., text editor, drawing app)
- **ActionHistory**: Use for logging independent events (e.g., transaction logs, audit trails, user activity)
- **SnapshotHistory**: Use when you need undo/redo with full state snapshots (e.g., game state, complex objects)
        }
    }
}
```

## Wallet Transaction Example

See the `wallet_svc` integration for a complete example of using this crate to track wallet transactions with undo/redo capabilities:

```rust
use wallet_svc::{WalletTransactionHistory, WalletTransactionHistoryBuilder};

// Create a history tracker
let history = WalletTransactionHistory::with_default_size();

// After a transaction, record it
let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
    .from_transaction(&transaction)
    .build();

history.record_transaction(before, after, desc).unwrap();

// Later, check if undo is available
if history.can_undo() {
    let previous_state = history.undo().unwrap();
    // Restore the wallet to previous_state.balance
}
```

## Design Pattern

This crate implements the **Memento Pattern**, which:

- Captures and externalizes an object's internal state without violating encapsulation
- Allows the object to be restored to this state later
- Provides undo/redo functionality
- Maintains a history of state changes

### Key Components

1. **History**: The main tracker that maintains undo/redo stacks
2. **HistoryEntry**: Represents a single state change with before/after states
3. **Trackable**: Trait for types that can provide meaningful diff descriptions
4. **SnapshotHistory**: Alternative implementation using full state snapshots

## Memory Considerations

- History trackers support configurable size limits
- Old entries are automatically removed when limits are exceeded
- Use `SnapshotHistory` for small state objects
- Use delta-based `History` when you can efficiently store just the changes

## Thread Safety

While the core types are not thread-safe by default, they work well with Rust's concurrency primitives:

```rust
use std::sync::{Arc, RwLock};
use history::History;

let history = Arc::new(RwLock::new(History::<MyState>::new(100)));

// Share across threads
let history_clone = Arc::clone(&history);
std::thread::spawn(move || {
    let mut h = history_clone.write().unwrap();
    h.record(/* ... */);
});
```

See `WalletTransactionHistory` in `wallet_svc` for a complete thread-safe wrapper implementation.

## License

Part of the Helio World project.
