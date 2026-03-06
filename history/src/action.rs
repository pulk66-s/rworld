use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action<T> {
    pub data: T,
    pub description: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: Option<serde_json::Value>,
}

impl<T> Action<T> {
    pub fn new(data: T, description: String) -> Self {
        Self {
            data,
            description,
            timestamp: Utc::now(),
            metadata: None,
        }
    }
    
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
    
    pub fn with_timestamp(mut self, timestamp: DateTime<Utc>) -> Self {
        self.timestamp = timestamp;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ActionHistory<T> {
    actions: VecDeque<Action<T>>,
    max_size: usize,
}

impl<T: Clone> ActionHistory<T> {
    pub fn new(max_size: usize) -> Self {
        Self {
            actions: VecDeque::new(),
            max_size,
        }
    }
    
    pub fn unlimited() -> Self {
        Self::new(usize::MAX)
    }
    
    pub fn record(&mut self, action: Action<T>) {
        self.actions.push_back(action);
        
        while self.actions.len() > self.max_size {
            self.actions.pop_front();
        }
    }
    
    pub fn count(&self) -> usize {
        self.actions.len()
    }
    
    pub fn latest(&self) -> Option<&Action<T>> {
        self.actions.back()
    }
    
    pub fn oldest(&self) -> Option<&Action<T>> {
        self.actions.front()
    }
    
    pub fn clear(&mut self) {
        self.actions.clear();
    }
    
    pub fn iter(&self) -> impl Iterator<Item = &Action<T>> {
        self.actions.iter()
    }
    
    pub fn iter_reverse(&self) -> impl Iterator<Item = &Action<T>> {
        self.actions.iter().rev()
    }
    
    pub fn all(&self) -> Vec<&Action<T>> {
        self.actions.iter().collect()
    }
    
    pub fn filter<F>(&self, predicate: F) -> Vec<&Action<T>>
    where
        F: Fn(&Action<T>) -> bool,
    {
        self.actions.iter().filter(|a| predicate(a)).collect()
    }
    
    pub fn range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<&Action<T>> {
        self.actions
            .iter()
            .filter(|a| a.timestamp >= start && a.timestamp <= end)
            .collect()
    }
    
    pub fn last_n(&self, n: usize) -> Vec<&Action<T>> {
        self.actions.iter().rev().take(n).collect()
    }
}
