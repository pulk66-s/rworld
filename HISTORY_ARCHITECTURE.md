# History Pattern Architecture

## Component Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    History Pattern Crate                    │
│                       (Generic, Reusable)                   │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌──────────────────┐         ┌────────────────────────┐  │
│  │   History<T>     │         │  SnapshotHistory<T>    │  │
│  │  (Delta-based)   │         │   (Snapshot-based)     │  │
│  ├──────────────────┤         ├────────────────────────┤  │
│  │ - past: Stack    │         │ - snapshots: Stack     │  │
│  │ - future: Stack  │         │ - current_index        │  │
│  │ - max_size       │         │ - max_size             │  │
│  ├──────────────────┤         ├────────────────────────┤  │
│  │ + record()       │         │ + snapshot()           │  │
│  │ + undo()         │         │ + undo()               │  │
│  │ + redo()         │         │ + redo()               │  │
│  └──────────────────┘         └────────────────────────┘  │
│                                                             │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              HistoryEntry<T>                         │  │
│  ├──────────────────────────────────────────────────────┤  │
│  │ - before: T                                          │  │
│  │ - after: T                                           │  │
│  │ - description: String                                │  │
│  │ - timestamp: DateTime                                │  │
│  │ - metadata: Option<JSON>                             │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
                             │
                             │ Uses
                             ▼
┌─────────────────────────────────────────────────────────────┐
│              Wallet Transaction History                     │
│               (Domain-Specific Wrapper)                     │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌────────────────────────────────────────────────────┐    │
│  │      WalletTransactionHistory                      │    │
│  ├────────────────────────────────────────────────────┤    │
│  │ - history: Arc<RwLock<History<State>>>             │    │
│  ├────────────────────────────────────────────────────┤    │
│  │ + record_transaction()                             │    │
│  │ + record_transaction_with_metadata()               │    │
│  │ + undo() -> WalletTransactionState                 │    │
│  │ + redo() -> WalletTransactionState                 │    │
│  │ + get_history(limit) -> Vec<Entry>                 │    │
│  └────────────────────────────────────────────────────┘    │
│                                                             │
│  ┌────────────────────────────────────────────────────┐    │
│  │      WalletTransactionState                        │    │
│  ├────────────────────────────────────────────────────┤    │
│  │ - user_id: UserId                                  │    │
│  │ - coin_id: CoinId                                  │    │
│  │ - balance: i64                                     │    │
│  │ - last_transaction: Option<Summary>                │    │
│  └────────────────────────────────────────────────────┘    │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## Data Flow

### Recording a Transaction

```
┌──────────────┐
│   Service    │
│ (add_coins)  │
└──────┬───────┘
       │ 1. Execute transaction
       ▼
┌──────────────────┐
│   Transaction    │ ← balance_before: 100
│    Complete      │ → balance_after: 150
└──────┬───────────┘
       │ 2. Build history entry
       ▼
┌────────────────────────────────┐
│ WalletTransactionHistoryBuilder│
│  .from_transaction(&tx)        │
│  .build()                      │
└────────┬───────────────────────┘
         │ 3. Record in history
         ▼
┌─────────────────────────────┐
│    WalletTransactionHistory │
│    .record_transaction()    │
└────────┬────────────────────┘
         │ 4. Store in stack
         ▼
┌─────────────────────────────┐
│      History<State>         │
│  past: [entry1, entry2,     │
│         entry3, entry4]     │
│  future: []                 │
└─────────────────────────────┘
```

### Undo Operation

```
┌──────────────┐
│    User      │
│  requests    │
│    undo      │
└──────┬───────┘
       │
       ▼
┌─────────────────────────────┐
│ WalletTransactionHistory    │
│    .undo()                  │
└────────┬────────────────────┘
         │ Pop from past stack
         ▼
┌─────────────────────────────┐     ┌──────────────────┐
│      History<State>         │     │   Past Stack     │
│                             │────→│ [e1, e2, e3]     │
│  past: [e1, e2, e3]         │     └──────────────────┘
│  future: [e4]               │     ┌──────────────────┐
│                             │────→│  Future Stack    │
└────────┬────────────────────┘     │ [e4]             │
         │ Return before state      └──────────────────┘
         ▼
┌─────────────────────────────┐
│  WalletTransactionState     │
│  balance: 100               │
└────────┬────────────────────┘
         │
         ▼
┌─────────────────────────────┐
│   Service Layer             │
│   (implements restoration)  │
└─────────────────────────────┘
```

### Redo Operation

```
┌──────────────┐
│    User      │
│  requests    │
│    redo      │
└──────┬───────┘
       │
       ▼
┌─────────────────────────────┐     ┌──────────────────┐
│      History<State>         │     │  Future Stack    │
│                             │────→│ [e4]             │
│  past: [e1, e2, e3]         │     └──────────────────┘
│  future: [e4]               │          │ Pop
└─────────────────────────────┘          ▼
                                    ┌──────────────────┐
                                    │   Past Stack     │
                                    │ [e1, e2, e3, e4] │
                                    └──────────────────┘
```

## Thread Safety Model

```
┌────────────────────────────────────────┐
│         Multiple Async Tasks           │
└─────┬────────────┬────────────┬────────┘
      │            │            │
      ▼            ▼            ▼
   Task 1       Task 2       Task 3
      │            │            │
      └────────────┼────────────┘
                   │
                   ▼
    ┌──────────────────────────────────┐
    │   Arc<RwLock<History<State>>>    │
    ├──────────────────────────────────┤
    │  Read: Multiple concurrent       │
    │  Write: Exclusive access         │
    └──────────────────────────────────┘
                   │
                   ▼
            ┌──────────────┐
            │ Shared State │
            └──────────────┘
```

## Memory Layout

### Delta-Based History

```
Entry 1: [Before(0) → After(100)]
Entry 2: [Before(100) → After(150)]
Entry 3: [Before(150) → After(120)]

Total: 6 state copies (2 per entry)
```

### Snapshot-Based History

```
Snapshot 1: State(0)
Snapshot 2: State(100)
Snapshot 3: State(150)
Snapshot 4: State(120)

Total: 4 state copies (1 per snapshot)
         + current_index pointer
```

## Integration Points

```
┌─────────────────────────────────────────────────────┐
│                  Helio World Services               │
├─────────────────────────────────────────────────────┤
│                                                     │
│  ┌──────────────┐  ┌──────────────┐               │
│  │ Wallet Service│  │ Album Service│               │
│  │  + History   ├──┤  + History?  │               │
│  └──────────────┘  └──────────────┘               │
│                                                     │
│  ┌──────────────┐  ┌──────────────┐               │
│  │ Card Service │  │Trading Service│              │
│  │  + History?  ├──┤  + History?   │              │
│  └──────────────┘  └──────────────┘               │
│                                                     │
│  ┌──────────────┐  ┌──────────────┐               │
│  │Auction Service│  │ Fight Service│               │
│  │  + History?  ├──┤  + History?   │              │
│  └──────────────┘  └──────────────┘               │
│                                                     │
└─────────────────────────────────────────────────────┘
                      │
                      │ All use
                      ▼
            ┌────────────────────┐
            │   history crate    │
            │  (Generic Pattern) │
            └────────────────────┘
```

## State Transition Diagram

```
                 ┌─────────────┐
                 │   Initial   │
                 │   State     │
                 └──────┬──────┘
                        │ record()
                        ▼
        ┌───────────────────────────────┐
        │      History Stack            │
        │                               │
        │  Past: [entry1]               │
        │  Future: []                   │
        └────────┬──────────────────────┘
                 │ record()
                 ▼
        ┌───────────────────────────────┐
        │  Past: [entry1, entry2]       │
        │  Future: []                   │
        └────────┬──────────────────────┘
                 │ undo()
                 ▼
        ┌───────────────────────────────┐
        │  Past: [entry1]               │
        │  Future: [entry2]             │◄─┐
        └────────┬──────────────────────┘  │
                 │ redo()                  │
                 └─────────────────────────┘
                          │
                          │ record()
                          ▼
        ┌───────────────────────────────┐
        │  Past: [entry1, entry3]       │ ← Future cleared
        │  Future: []                   │
        └───────────────────────────────┘
```

## Performance Characteristics

```
Operation          Time Complexity    Space Complexity
──────────────────────────────────────────────────────
record()           O(1)*              O(n)
undo()             O(1)               O(1)
redo()             O(1)               O(1)
can_undo()         O(1)               O(1)
can_redo()         O(1)               O(1)
get_history(n)     O(n)               O(n)
clear()            O(1)               O(1)

* O(1) amortized, may trigger O(1) eviction
```

## Configuration Options

```rust
// Memory Management
History::new(100)          // Limited to 100 entries
History::unlimited()       // No limit (use carefully!)

WalletTransactionHistory::new(1000)           // Custom limit
WalletTransactionHistory::with_default_size() // Default: 100

// Thread Safety
Arc<RwLock<History<T>>>   // Multiple readers OR one writer
Arc<Mutex<History<T>>>    // Alternative: simpler but less concurrent

// Metadata Storage
entry.with_metadata(json!({ ... }))  // Optional JSON metadata
```
