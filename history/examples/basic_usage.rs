use history::{History, HistoryEntry, Trackable};

#[derive(Debug, Clone)]
struct Counter {
    value: i32,
    label: String,
}

impl Trackable for Counter {
    fn diff_description(&self, other: &Self) -> String {
        let diff = other.value - self.value;
        if diff > 0 {
            format!("{}: +{} (now {})", other.label, diff, other.value)
        } else {
            format!("{}: {} (now {})", other.label, diff, other.value)
        }
    }
}

fn main() {
    println!("=== Basic History Pattern Example ===\n");
    
    // Create a history tracker
    let mut history = History::new(10);
    
    // Initial state
    let mut current = Counter {
        value: 0,
        label: "Counter".to_string(),
    };
    
    println!("Initial state: {}", current.value);
    
    // Perform some operations
    let operations = vec![
        ("Add 5", 5),
        ("Add 10", 10),
        ("Subtract 3", -3),
        ("Add 7", 7),
    ];
    
    for (desc, delta) in operations {
        let before = current.clone();
        current.value += delta;
        let after = current.clone();
        
        let entry = HistoryEntry::new(before, after, desc.to_string());
        history.record(entry);
        
        println!("{}: value is now {}", desc, current.value);
    }
    
    println!("\n--- History Summary ---");
    println!("Total operations: {}", history.undo_count());
    println!("Can undo: {}", history.can_undo());
    println!("Can redo: {}", history.can_redo());
    
    // Demonstrate undo
    println!("\n--- Undo Operations ---");
    while history.can_undo() {
        let entry = history.undo().unwrap();
        println!("Undoing '{}': {} → {}", 
            entry.description, 
            entry.after.value,
            entry.before.value
        );
    }
    
    // Demonstrate redo
    println!("\n--- Redo Operations ---");
    let redo_count = 2;
    for _ in 0..redo_count {
        if let Ok(entry) = history.redo() {
            println!("Redoing '{}': {} → {}", 
                entry.description,
                entry.before.value,
                entry.after.value
            );
        }
    }
    
    println!("\n--- Final State ---");
    println!("Can undo: {} (count: {})", history.can_undo(), history.undo_count());
    println!("Can redo: {} (count: {})", history.can_redo(), history.redo_count());
    
    // Show history
    println!("\n--- Complete History ---");
    for (i, entry) in history.undo_iter().enumerate() {
        println!("{}: {} [{}]", 
            i + 1,
            entry.description,
            entry.timestamp.format("%H:%M:%S")
        );
    }
}
