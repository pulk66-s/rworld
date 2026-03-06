use crate::wallet::{Transaction, TransactionType, TransactionWithCoin};
use history::{History, HistoryEntry, HistoryResult, Trackable};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use user_svc::UserId;

/// Represents a wallet transaction state for history tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletTransactionState {
    pub user_id: UserId,
    pub balance: i64,
    pub coin_id: i64,
    pub last_transaction: Option<TransactionSummary>,
}

/// Lightweight transaction summary for history tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionSummary {
    pub transaction_id: i64,
    pub transaction_type: TransactionType,
    pub amount: i64,
    pub description: Option<String>,
}

impl From<&Transaction> for TransactionSummary {
    fn from(tx: &Transaction) -> Self {
        Self {
            transaction_id: tx.transaction_id,
            transaction_type: tx.transaction_type.clone(),
            amount: tx.amount,
            description: tx.description.clone(),
        }
    }
}

impl From<&TransactionWithCoin> for TransactionSummary {
    fn from(tx: &TransactionWithCoin) -> Self {
        Self {
            transaction_id: tx.transaction_id,
            transaction_type: tx.transaction_type.clone(),
            amount: tx.amount,
            description: tx.description.clone(),
        }
    }
}

impl Trackable for WalletTransactionState {
    fn diff_description(&self, other: &Self) -> String {
        if let (Some(_before_tx), Some(after_tx)) = (&self.last_transaction, &other.last_transaction) {
            format!(
                "{:?}: {} coins (balance {} → {})",
                after_tx.transaction_type,
                after_tx.amount,
                self.balance,
                other.balance
            )
        } else {
            format!("Balance changed: {} → {}", self.balance, other.balance)
        }
    }
}

/// Manager for tracking wallet transaction history with undo/redo capabilities
#[derive(Clone)]
pub struct WalletTransactionHistory {
    history: Arc<RwLock<History<WalletTransactionState>>>,
}

impl WalletTransactionHistory {
    /// Create a new transaction history tracker with a maximum size
    pub fn new(max_size: usize) -> Self {
        Self {
            history: Arc::new(RwLock::new(History::new(max_size))),
        }
    }
    
    /// Create a new transaction history tracker with default size (100 entries)
    pub fn with_default_size() -> Self {
        Self::new(100)
    }
    
    /// Record a transaction in history
    pub fn record_transaction(
        &self,
        before_state: WalletTransactionState,
        after_state: WalletTransactionState,
        description: String,
    ) -> Result<(), String> {
        let mut history = self.history.write().map_err(|e| format!("Lock error: {}", e))?;
        let entry = HistoryEntry::new(before_state, after_state, description);
        history.record(entry);
        Ok(())
    }
    
    /// Record a transaction with metadata
    pub fn record_transaction_with_metadata(
        &self,
        before_state: WalletTransactionState,
        after_state: WalletTransactionState,
        description: String,
        metadata: serde_json::Value,
    ) -> Result<(), String> {
        let mut history = self.history.write().map_err(|e| format!("Lock error: {}", e))?;
        let entry = HistoryEntry::new(before_state, after_state, description)
            .with_metadata(metadata);
        history.record(entry);
        Ok(())
    }
    
    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        self.history.read().map(|h| h.can_undo()).unwrap_or(false)
    }
    
    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        self.history.read().map(|h| h.can_redo()).unwrap_or(false)
    }
    
    /// Undo the last transaction and return the state to restore
    pub fn undo(&self) -> HistoryResult<WalletTransactionState> {
        let mut history = self.history.write()
            .map_err(|_| history::HistoryError::InvalidState)?;
        let entry = history.undo()?;
        Ok(entry.before)
    }
    
    /// Redo the last undone transaction and return the state to restore
    pub fn redo(&self) -> HistoryResult<WalletTransactionState> {
        let mut history = self.history.write()
            .map_err(|_| history::HistoryError::InvalidState)?;
        let entry = history.redo()?;
        Ok(entry.after)
    }
    
    /// Get the number of entries in the undo stack
    pub fn undo_count(&self) -> usize {
        self.history.read().map(|h| h.undo_count()).unwrap_or(0)
    }
    
    /// Get the number of entries in the redo stack
    pub fn redo_count(&self) -> usize {
        self.history.read().map(|h| h.redo_count()).unwrap_or(0)
    }
    
    /// Get the most recent transaction state
    pub fn peek_last(&self) -> Option<WalletTransactionState> {
        self.history.read().ok()
            .and_then(|h| h.peek_last().map(|e| e.after.clone()))
    }
    
    /// Get transaction history entries (most recent first)
    pub fn get_history(&self, limit: usize) -> Vec<HistoryEntry<WalletTransactionState>> {
        self.history.read()
            .map(|h| h.undo_iter().take(limit).cloned().collect())
            .unwrap_or_default()
    }
    
    /// Clear all history
    pub fn clear(&self) {
        if let Ok(mut history) = self.history.write() {
            history.clear();
        }
    }
}

/// Builder for creating wallet transaction history entries
pub struct WalletTransactionHistoryBuilder {
    user_id: UserId,
    coin_id: i64,
    balance_before: i64,
    balance_after: i64,
    transaction: Option<TransactionSummary>,
    description: Option<String>,
}

impl WalletTransactionHistoryBuilder {
    pub fn new(user_id: UserId, coin_id: i64) -> Self {
        Self {
            user_id,
            coin_id,
            balance_before: 0,
            balance_after: 0,
            transaction: None,
            description: None,
        }
    }
    
    pub fn balance_before(mut self, balance: i64) -> Self {
        self.balance_before = balance;
        self
    }
    
    pub fn balance_after(mut self, balance: i64) -> Self {
        self.balance_after = balance;
        self
    }
    
    pub fn transaction(mut self, tx: TransactionSummary) -> Self {
        self.transaction = Some(tx);
        self
    }
    
    pub fn from_transaction(mut self, tx: &TransactionWithCoin) -> Self {
        self.balance_before = tx.balance_before;
        self.balance_after = tx.balance_after;
        self.transaction = Some(tx.into());
        self
    }
    
    pub fn description(mut self, desc: String) -> Self {
        self.description = Some(desc);
        self
    }
    
    pub fn build(self) -> (WalletTransactionState, WalletTransactionState, String) {
        let before = WalletTransactionState {
            user_id: self.user_id,
            balance: self.balance_before,
            coin_id: self.coin_id,
            last_transaction: None,
        };
        
        let after = WalletTransactionState {
            user_id: self.user_id,
            balance: self.balance_after,
            coin_id: self.coin_id,
            last_transaction: self.transaction.clone(),
        };
        
        let description = self.description.unwrap_or_else(|| {
            if let Some(ref tx) = self.transaction {
                format!(
                    "{:?} {} coins",
                    tx.transaction_type,
                    tx.amount
                )
            } else {
                format!("Balance changed: {} → {}", self.balance_before, self.balance_after)
            }
        });
        
        (before, after, description)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_wallet_transaction_history() {
        let history = WalletTransactionHistory::new(10);
        
        let before = WalletTransactionState {
            user_id: 1,
            balance: 100,
            coin_id: 1,
            last_transaction: None,
        };
        
        let after = WalletTransactionState {
            user_id: 1,
            balance: 150,
            coin_id: 1,
            last_transaction: Some(TransactionSummary {
                transaction_id: 1,
                transaction_type: TransactionType::Add,
                amount: 50,
                description: Some("Test add".to_string()),
            }),
        };
        
        history.record_transaction(before, after, "Added 50 coins".to_string()).unwrap();
        
        assert!(history.can_undo());
        assert_eq!(history.undo_count(), 1);
        
        let undone_state = history.undo().unwrap();
        assert_eq!(undone_state.balance, 100);
        
        assert!(history.can_redo());
        let redone_state = history.redo().unwrap();
        assert_eq!(redone_state.balance, 150);
    }
    
    #[test]
    fn test_history_builder() {
        let (before, after, desc) = WalletTransactionHistoryBuilder::new(1, 1)
            .balance_before(100)
            .balance_after(150)
            .transaction(TransactionSummary {
                transaction_id: 1,
                transaction_type: TransactionType::Add,
                amount: 50,
                description: None,
            })
            .build();
        
        assert_eq!(before.balance, 100);
        assert_eq!(after.balance, 150);
        assert!(desc.contains("Add"));
    }
}
