use history::SnapshotHistory;

#[derive(Debug, Clone)]
struct TextEditor {
    content: String,
    cursor_position: usize,
}

impl TextEditor {
    fn new() -> Self {
        Self {
            content: String::new(),
            cursor_position: 0,
        }
    }
    
    fn insert(&mut self, text: &str) {
        self.content.insert_str(self.cursor_position, text);
        self.cursor_position += text.len();
    }
    
    fn delete(&mut self, count: usize) {
        if self.cursor_position >= count {
            let start = self.cursor_position - count;
            self.content.drain(start..self.cursor_position);
            self.cursor_position = start;
        }
    }
    
    fn move_cursor(&mut self, position: usize) {
        self.cursor_position = position.min(self.content.len());
    }
}

fn main() {
    println!("=== Snapshot History Example: Text Editor ===\n");
    
    let mut editor = TextEditor::new();
    let mut history = SnapshotHistory::new(editor.clone(), 20);
    
    // Simulate editing operations
    println!("Initial state: '{}'", editor.content);
    
    // Type "Hello"
    editor.insert("Hello");
    history.snapshot(editor.clone(), "Typed 'Hello'".to_string());
    println!("After typing 'Hello': '{}'", editor.content);
    
    // Type " World"
    editor.insert(" World");
    history.snapshot(editor.clone(), "Typed ' World'".to_string());
    println!("After typing ' World': '{}'", editor.content);
    
    // Add punctuation
    editor.insert("!");
    history.snapshot(editor.clone(), "Added '!'".to_string());
    println!("After adding '!': '{}'", editor.content);
    
    // Delete 6 characters (World!)
    editor.delete(6);
    history.snapshot(editor.clone(), "Deleted 'World!'".to_string());
    println!("After deleting: '{}'", editor.content);
    
    // Type "Rust"
    editor.insert(" Rust!");
    history.snapshot(editor.clone(), "Typed ' Rust!'".to_string());
    println!("After typing ' Rust!': '{}'", editor.content);
    
    // Show all snapshots
    println!("\n--- Snapshot History ---");
    for (i, snapshot) in history.all_snapshots().iter().enumerate() {
        println!("{}: {} -> '{}'", 
            i,
            snapshot.description,
            snapshot.state.content
        );
    }
    
    // Undo operations
    println!("\n--- Undo Operations ---");
    for _ in 0..3 {
        if let Ok(state) = history.undo() {
            println!("After undo: '{}'", state.content);
        }
    }
    
    // Redo operations
    println!("\n--- Redo Operations ---");
    for _ in 0..2 {
        if let Ok(state) = history.redo() {
            println!("After redo: '{}'", state.content);
        }
    }
    
    // Final state
    println!("\n--- Final State ---");
    if let Some(current) = history.current() {
        println!("Content: '{}'", current.content);
        println!("Cursor: {}", current.cursor_position);
    }
    println!("Can undo: {}", history.can_undo());
    println!("Can redo: {}", history.can_redo());
}
