// This example demonstrates how to use the WalletTransactionHistory
// to track wallet operations with undo/redo capability.
//
// Note: This is a demonstration of the history pattern API.
// It shows the state tracking functionality without requiring a live database.

use wallet_svc::{
    TransactionType, WalletTransactionHistory, WalletTransactionHistoryBuilder,
    TransactionSummary,
};

fn main() {
    println!("=== Wallet Transaction History Example ===\n");
    
    // Create a history tracker for a user's wallet
    let history = WalletTransactionHistory::with_default_size();
    let user_id = 1;
    let coin_id = 1; // Gold coins
    
    println!("User ID: {}", user_id);
    println!("Coin ID: {} (Gold)\n", coin_id);
    
    // Simulate a series of wallet transactions
    println!("--- Performing Transactions ---");
    
    // Transaction 1: Initial deposit
    let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
        .balance_before(0)
        .balance_after(100)
        .transaction(TransactionSummary {
            transaction_id: 1,
            transaction_type: TransactionType::Add,
            amount: 100,
            description: Some("Welcome bonus".to_string()),
        })
        .description("Initial deposit of 100 gold coins".to_string())
        .build();
    
    history.record_transaction(before, after, desc).unwrap();
    println!("✓ Added 100 coins (welcome bonus) - Balance: 100");
    
    // Transaction 2: Purchase deduction
    let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
        .balance_before(100)
        .balance_after(70)
        .transaction(TransactionSummary {
            transaction_id: 2,
            transaction_type: TransactionType::Deduct,
            amount: 30,
            description: Some("Premium item purchase".to_string()),
        })
        .build();
    
    history.record_transaction(before, after, desc).unwrap();
    println!("✓ Deducted 30 coins (item purchase) - Balance: 70");
    
    // Transaction 3: Quest reward
    let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
        .balance_before(70)
        .balance_after(120)
        .transaction(TransactionSummary {
            transaction_id: 3,
            transaction_type: TransactionType::Add,
            amount: 50,
            description: Some("Quest completion reward".to_string()),
        })
        .build();
    
    history.record_transaction(before, after, desc).unwrap();
    println!("✓ Added 50 coins (quest reward) - Balance: 120");
    
    // Transaction 4: Another purchase
    let (before, after, desc) = WalletTransactionHistoryBuilder::new(user_id, coin_id)
        .balance_before(120)
        .balance_after(85)
        .transaction(TransactionSummary {
            transaction_id: 4,
            transaction_type: TransactionType::Deduct,
            amount: 35,
            description: Some("Card pack purchase".to_string()),
        })
        .build();
    
    history.record_transaction(before, after, desc).unwrap();
    println!("✓ Deducted 35 coins (card pack) - Balance: 85");
    
    // Show history status
    println!("\n--- History Status ---");
    println!("Total transactions tracked: {}", history.undo_count());
    println!("Can undo: {}", history.can_undo());
    println!("Can redo: {}", history.can_redo());
    
    // View transaction history
    println!("\n--- Transaction History (Recent First) ---");
    let entries = history.get_history(10);
    for (i, entry) in entries.iter().enumerate() {
        println!("\n{}. {}", i + 1, entry.description);
        println!("   Time: {}", entry.timestamp.format("%Y-%m-%d %H:%M:%S"));
        println!("   Before: {} coins", entry.before.balance);
        println!("   After:  {} coins", entry.after.balance);
        
        if let Some(ref tx) = entry.after.last_transaction {
            println!("   Type: {:?}", tx.transaction_type);
            println!("   Amount: {}", tx.amount);
            if let Some(ref desc) = tx.description {
                println!("   Description: {}", desc);
            }
        }
    }
    
    // Demonstrate undo functionality
    println!("\n--- Undo Operations ---");
    
    if let Some(current_state) = history.peek_last() {
        println!("Current balance: {}", current_state.balance);
    }
    
    // Undo last transaction
    match history.undo() {
        Ok(previous_state) => {
            println!("✓ Undone last transaction");
            println!("  Restored balance: {}", previous_state.balance);
            println!("  This would restore to balance: {}", previous_state.balance);
        }
        Err(e) => println!("✗ Cannot undo: {}", e),
    }
    
    // Undo another
    match history.undo() {
        Ok(previous_state) => {
            println!("✓ Undone another transaction");
            println!("  Restored balance: {}", previous_state.balance);
        }
        Err(e) => println!("✗ Cannot undo: {}", e),
    }
    
    println!("\n--- After Undo ---");
    println!("Undo count: {}", history.undo_count());
    println!("Redo count: {}", history.redo_count());
    
    // Demonstrate redo functionality
    println!("\n--- Redo Operations ---");
    
    match history.redo() {
        Ok(next_state) => {
            println!("✓ Redone transaction");
            println!("  Restored balance: {}", next_state.balance);
        }
        Err(e) => println!("✗ Cannot redo: {}", e),
    }
    
    println!("\n--- Final State ---");
    println!("Undo count: {}", history.undo_count());
    println!("Redo count: {}", history.redo_count());
    println!("Can undo: {}", history.can_undo());
    println!("Can redo: {}", history.can_redo());
    
    if let Some(state) = history.peek_last() {
        println!("Current tracked balance: {}", state.balance);
    }
    
    println!("\n--- Important Notes ---");
    println!("• The history pattern tracks state changes");
    println!("• Undo/Redo returns the state to restore");
    println!("• Actual restoration requires service layer implementation");
    println!("• This is useful for audit trails and debugging");
    println!("• In production, combine with proper authorization and validation");
}
