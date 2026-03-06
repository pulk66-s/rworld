use std::collections::VecDeque;
use crate::entry::HistoryEntry;
use crate::error::{HistoryError, HistoryResult};

/// A history tracker that supports undo/redo operations
#[derive(Debug, Clone)]
pub struct History<T> {
    /// Stack of past changes (undo stack)
    past: VecDeque<HistoryEntry<T>>,
    
    /// Stack of undone changes (redo stack)
    future: VecDeque<HistoryEntry<T>>,
    
    /// Maximum number of history entries to keep
    max_size: usize,
}

impl<T: Clone> History<T> {
    /// Create a new history tracker with a maximum size
    pub fn new(max_size: usize) -> Self {
        Self {
            past: VecDeque::new(),
            future: VecDeque::new(),
            max_size,
        }
    }
    
    /// Create a new history tracker with unlimited size
    pub fn unlimited() -> Self {
        Self::new(usize::MAX)
    }
    
    /// Record a change in history
    pub fn record(&mut self, entry: HistoryEntry<T>) {
        // Clear the redo stack when a new change is recorded
        self.future.clear();
        
        // Add to the undo stack
        self.past.push_back(entry);
        
        // Enforce max size by removing oldest entries
        while self.past.len() > self.max_size {
            self.past.pop_front();
        }
    }
    
    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    
    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    
    /// Get the most recent change without removing it
    pub fn peek_last(&self) -> Option<&HistoryEntry<T>> {
        self.past.back()
    }
    
    /// Undo the last change and return the entry
    pub fn undo(&mut self) -> HistoryResult<HistoryEntry<T>> {
        let entry = self.past.pop_back().ok_or(HistoryError::NoHistoryToUndo)?;
        self.future.push_back(entry.clone());
        Ok(entry)
    }
    
    /// Redo the last undone change and return the entry
    pub fn redo(&mut self) -> HistoryResult<HistoryEntry<T>> {
        let entry = self.future.pop_back().ok_or(HistoryError::NoHistoryToRedo)?;
        self.past.push_back(entry.clone());
        Ok(entry)
    }
    
    /// Get the number of entries in the undo stack
    pub fn undo_count(&self) -> usize {
        self.past.len()
    }
    
    /// Get the number of entries in the redo stack
    pub fn redo_count(&self) -> usize {
        self.future.len()
    }
    
    /// Clear all history
    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }
    
    /// Get an iterator over the undo stack (most recent first)
    pub fn undo_iter(&self) -> impl Iterator<Item = &HistoryEntry<T>> {
        self.past.iter().rev()
    }
    
    /// Get an iterator over the redo stack (most recent first)
    pub fn redo_iter(&self) -> impl Iterator<Item = &HistoryEntry<T>> {
        self.future.iter().rev()
    }
    
    /// Get all entries in chronological order (oldest to newest)
    pub fn all_entries(&self) -> Vec<&HistoryEntry<T>> {
        self.past.iter().collect()
    }
}
