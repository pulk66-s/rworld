# Wallet Transaction History

This module provides history tracking for wallet transactions using the history pattern. It enables undo/redo functionality for wallet operations, making it possible to track and potentially reverse transaction history.

## Features

- Track wallet transaction state changes
- Undo/redo support for transactions
- Thread-safe implementation
- Configurable history size
- Metadata support for additional context
- Builder pattern for easy history entry creation

## Quick Start

### Basic Usage

```rust
use wallet_svc::{WalletTransactionHistory, WalletTransactionHistoryBuilder};

// Create a history tracker with default size (100 entries)
let history = WalletTransactionHistory::with_default_size();

// After performing a transaction, record it in history
let (before_state, after_state, description) = 
    WalletTransactionHistoryBuilder::new(user_id, coin_id)
        .balance_before(100)
        .balance_after(150)
        .transaction(transaction_summary)
        .build();

history.record_transaction(before_state, after_state, description)
    .expect("Failed to record transaction");

// Check history status
println!("Can undo: {}", history.can_undo());
println!("Undo count: {}", history.undo_count());
```

### Recording from TransactionWithCoin

```rust
use wallet_svc::{WalletTransactionHistory, WalletTransactionHistoryBuilder};

// After a successful transaction
let (transaction, wallet) = service.add_coins(user_id, coin_id, 50, Some("Reward".to_string()))
    .await?;

// Record in history using the builder
let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
    .from_transaction(&transaction)  // Automatically extracts balances
    .build();

history.record_transaction(before, after, desc)?;
```

### Undo/Redo Operations

```rust
// Undo the last transaction
if history.can_undo() {
    match history.undo() {
        Ok(previous_state) => {
            println!("Restored to balance: {}", previous_state.balance);
            // Apply the restoration in your service layer
            // Note: This only provides the state; you need to implement
            // the actual restoration logic in your service
        }
        Err(e) => eprintln!("Cannot undo: {}", e),
    }
}

// Redo a previously undone transaction
if history.can_redo() {
    match history.redo() {
        Ok(next_state) => {
            println!("Restored to balance: {}", next_state.balance);
        }
        Err(e) => eprintln!("Cannot redo: {}", e),
    }
}
```

### Adding Metadata

```rust
use serde_json::json;

let metadata = json!({
    "ip_address": "192.168.1.1",
    "user_agent": "Mozilla/5.0...",
    "source": "web_app"
});

history.record_transaction_with_metadata(
    before_state,
    after_state,
    "Premium purchase".to_string(),
    metadata
)?;
```

### Viewing History

```rust
// Get recent history entries
let recent_entries = history.get_history(10);  // Last 10 entries

for entry in recent_entries {
    println!("Transaction: {}", entry.description);
    println!("  Before: balance = {}", entry.before.balance);
    println!("  After: balance = {}", entry.after.balance);
    println!("  Time: {}", entry.timestamp);
    
    if let Some(tx) = &entry.after.last_transaction {
        println!("  Type: {:?}", tx.transaction_type);
        println!("  Amount: {}", tx.amount);
    }
}
```

## Integration Example

Here's a complete example of integrating history tracking into a wallet service:

```rust
use wallet_svc::*;
use std::sync::Arc;

pub struct WalletServiceWithHistory<S: WalletStorage + CoinStorage> {
    service: WalletService<S>,
    history: Arc<WalletTransactionHistory>,
}

impl<S: WalletStorage + CoinStorage> WalletServiceWithHistory<S> {
    pub fn new(service: WalletService<S>) -> Self {
        Self {
            service,
            history: Arc::new(WalletTransactionHistory::with_default_size()),
        }
    }
    
    pub async fn add_coins_with_history(
        &self,
        user_id: UserId,
        coin_id: CoinId,
        amount: i64,
        description: Option<String>,
    ) -> WalletServiceResult<(TransactionWithCoin, WalletWithCoin)> {
        // Perform the transaction
        let result = self.service.add_coins(user_id, coin_id, amount, description).await?;
        
        // Record in history
        let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
            .from_transaction(&result.0)
            .build();
        
        let _ = self.history.record_transaction(before, after, desc);
        
        Ok(result)
    }
    
    pub fn get_history(&self) -> Arc<WalletTransactionHistory> {
        Arc::clone(&self.history)
    }
}
```

## Important Notes

### Read-Only History

The history tracking in this implementation is **read-only** and designed for:
- Auditing purposes
- Viewing past transactions
- Understanding state changes
- Debugging and analysis

### Undo/Redo Limitations

While the history pattern provides undo/redo *state information*, actually reversing a transaction requires:
1. Application-level business logic
2. Proper authorization checks
3. Database transaction handling
4. Consistency validation

The undo/redo methods return the previous/next state, but your service layer must implement the actual restoration logic.

### Example Restoration Logic

```rust
pub async fn restore_to_state(
    &self,
    state: WalletTransactionState,
    reason: String,
) -> WalletServiceResult<()> {
    // Verify the user and wallet exist
    let current_wallet = self.service
        .get_wallet(state.user_id, state.coin_id)
        .await?
        .ok_or(WalletServiceError::WalletNotFound)?;
    
    // Calculate the difference
    let balance_diff = state.balance - current_wallet.balance;
    
    // Apply the correction
    if balance_diff > 0 {
        self.service.add_coins(
            state.user_id,
            state.coin_id,
            balance_diff,
            Some(format!("Restoration: {}", reason))
        ).await?;
    } else if balance_diff < 0 {
        self.service.deduct_coins(
            state.user_id,
            state.coin_id,
            -balance_diff,
            Some(format!("Restoration: {}", reason))
        ).await?;
    }
    
    Ok(())
}
```

## Thread Safety

`WalletTransactionHistory` is thread-safe and can be shared across async tasks:

```rust
use std::sync::Arc;

let history = Arc::new(WalletTransactionHistory::with_default_size());

// Clone and share across async tasks
let history_clone = Arc::clone(&history);
tokio::spawn(async move {
    // Use history_clone
});
```

## Memory Management

The history tracker has a configurable maximum size:

```rust
// Custom size (e.g., 1000 entries)
let history = WalletTransactionHistory::new(1000);

// Default size (100 entries)
let history = WalletTransactionHistory::with_default_size();

// Clear all history
history.clear();
```

When the limit is reached, the oldest entries are automatically removed.

## Types

### WalletTransactionState

Represents a wallet's state at a point in time:

- `user_id`: The user who owns the wallet
- `balance`: The wallet balance at this point
- `coin_id`: The type of coin
- `last_transaction`: The transaction that led to this state (optional)

### TransactionSummary

A lightweight representation of a transaction:

- `transaction_id`: Unique identifier
- `transaction_type`: Add, Deduct, or Transfer
- `amount`: The transaction amount
- `description`: Optional description

## Performance Considerations

- Each history entry stores two complete `WalletTransactionState` objects
- Keep history size reasonable for your use case
- Consider archiving old history to persistent storage
- The builder pattern helps reduce boilerplate without performance overhead
