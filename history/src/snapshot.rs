use std::collections::VecDeque;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::error::{HistoryError, HistoryResult};

/// A snapshot-based history tracker that stores full state snapshots
#[derive(Debug, Clone)]
pub struct SnapshotHistory<T> {
    snapshots: VecDeque<Snapshot<T>>,
    current_index: usize,
    max_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot<T> {
    pub state: T,
    pub description: String,
    pub timestamp: DateTime<Utc>,
}

impl<T: Clone> SnapshotHistory<T> {
    pub fn new(initial_state: T, max_size: usize) -> Self {
        let mut snapshots = VecDeque::new();
        snapshots.push_back(Snapshot {
            state: initial_state,
            description: "Initial state".to_string(),
            timestamp: Utc::now(),
        });
        
        Self {
            snapshots,
            current_index: 0,
            max_size,
        }
    }
    
    /// Take a snapshot of the current state
    pub fn snapshot(&mut self, state: T, description: String) {
        // Remove any snapshots after the current index (forward history)
        while self.snapshots.len() > self.current_index + 1 {
            self.snapshots.pop_back();
        }
        
        // Add the new snapshot
        self.snapshots.push_back(Snapshot {
            state,
            description,
            timestamp: Utc::now(),
        });
        
        // Enforce max size
        while self.snapshots.len() > self.max_size {
            self.snapshots.pop_front();
            if self.current_index > 0 {
                self.current_index -= 1;
            }
        }
        
        self.current_index = self.snapshots.len() - 1;
    }
    
    /// Get the current state
    pub fn current(&self) -> Option<&T> {
        self.snapshots.get(self.current_index).map(|s| &s.state)
    }
    
    /// Undo to the previous snapshot
    pub fn undo(&mut self) -> HistoryResult<&T> {
        if self.current_index == 0 {
            return Err(HistoryError::NoHistoryToUndo);
        }
        self.current_index -= 1;
        Ok(&self.snapshots[self.current_index].state)
    }
    
    /// Redo to the next snapshot
    pub fn redo(&mut self) -> HistoryResult<&T> {
        if self.current_index >= self.snapshots.len() - 1 {
            return Err(HistoryError::NoHistoryToRedo);
        }
        self.current_index += 1;
        Ok(&self.snapshots[self.current_index].state)
    }
    
    pub fn can_undo(&self) -> bool {
        self.current_index > 0
    }
    
    pub fn can_redo(&self) -> bool {
        self.current_index < self.snapshots.len() - 1
    }
    
    /// Get all snapshots
    pub fn all_snapshots(&self) -> Vec<&Snapshot<T>> {
        self.snapshots.iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_history() {
        let mut history = SnapshotHistory::new(0, 10);
        
        history.snapshot(10, "Added 10".to_string());
        history.snapshot(20, "Added 10 more".to_string());
        
        assert_eq!(*history.current().unwrap(), 20);
        assert_eq!(*history.undo().unwrap(), 10);
        assert_eq!(*history.redo().unwrap(), 20);
    }
}
