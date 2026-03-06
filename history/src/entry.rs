use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a single change in history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry<T> {
    /// The state before the change
    pub before: T,
    
    /// The state after the change
    pub after: T,
    
    /// Description of what changed
    pub description: String,
    
    /// When the change occurred
    pub timestamp: DateTime<Utc>,
    
    /// Optional metadata associated with this change
    pub metadata: Option<serde_json::Value>,
}

impl<T> HistoryEntry<T> {
    pub fn new(before: T, after: T, description: String) -> Self {
        Self {
            before,
            after,
            description,
            timestamp: Utc::now(),
            metadata: None,
        }
    }
    
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}
