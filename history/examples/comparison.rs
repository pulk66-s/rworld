use history::{Action, ActionHistory, History, HistoryEntry};

/// Example demonstrating ActionHistory for bank transactions
fn bank_transaction_example() {
    println!("=== Bank Transaction History Example ===\n");
    
    #[derive(Debug, Clone)]
    struct BankTransaction {
        amount: i64,
        account: String,
        transaction_type: String,
    }
    
    let mut transaction_history = ActionHistory::new(100);
    
    // Record independent transactions
    transaction_history.record(Action::new(
        BankTransaction {
            amount: 1000,
            account: "savings".to_string(),
            transaction_type: "deposit".to_string(),
        },
        "Initial deposit".to_string(),
    ));
    
    transaction_history.record(Action::new(
        BankTransaction {
            amount: -50,
            account: "savings".to_string(),
            transaction_type: "withdrawal".to_string(),
        },
        "ATM withdrawal".to_string(),
    ));
    
    transaction_history.record(Action::new(
        BankTransaction {
            amount: 200,
            account: "savings".to_string(),
            transaction_type: "deposit".to_string(),
        },
        "Paycheck deposit".to_string(),
    ));
    
    println!("Total transactions: {}", transaction_history.count());
    println!("\nAll transactions:");
    for action in transaction_history.iter() {
        println!(
            "  {} | {:>6} | {} | {}",
            action.timestamp.format("%Y-%m-%d %H:%M:%S"),
            action.data.amount,
            action.data.account,
            action.description
        );
    }
    
    // Filter deposits only
    let deposits = transaction_history.filter(|a| a.data.amount > 0);
    println!("\nDeposits only: {} transactions", deposits.len());
}

/// Example demonstrating History for state changes with undo/redo
fn text_editor_example() {
    println!("\n\n=== Text Editor State Changes Example ===\n");
    
    let mut editor_history = History::<String>::new(50);
    
    // Track state changes
    let mut current_text = String::new();
    
    // User types "Hello"
    let previous = current_text.clone();
    current_text = "Hello".to_string();
    editor_history.record(HistoryEntry::new(
        previous,
        current_text.clone(),
        "Typed 'Hello'".to_string(),
    ));
    
    // User types " World"
    let previous = current_text.clone();
    current_text = "Hello World".to_string();
    editor_history.record(HistoryEntry::new(
        previous,
        current_text.clone(),
        "Typed ' World'".to_string(),
    ));
    
    // User types "!"
    let previous = current_text.clone();
    current_text = "Hello World!".to_string();
    editor_history.record(HistoryEntry::new(
        previous,
        current_text.clone(),
        "Typed '!'".to_string(),
    ));
    
    println!("Current text: '{}'", current_text);
    println!("Can undo: {}", editor_history.can_undo());
    
    // Undo last change
    if let Ok(entry) = editor_history.undo() {
        current_text = entry.before;
        println!("\nUndid: {}", entry.description);
        println!("Current text: '{}'", current_text);
    }
    
    // Undo another change
    if let Ok(entry) = editor_history.undo() {
        current_text = entry.before;
        println!("Undid: {}", entry.description);
        println!("Current text: '{}'", current_text);
    }
    
    // Redo
    if let Ok(entry) = editor_history.redo() {
        current_text = entry.after;
        println!("\nRedid: {}", entry.description);
        println!("Current text: '{}'", current_text);
    }
    
    println!("\nHistory stack: {} undo, {} redo", 
             editor_history.undo_count(), 
             editor_history.redo_count());
}

fn main() {
    bank_transaction_example();
    text_editor_example();
}
