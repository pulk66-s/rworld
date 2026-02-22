use user::User;

use crate::{Transaction, TransactionHistoryStorage, WalletBalance};

pub struct Wallet {
    id: u32,
    user: User,
    history_storage: TransactionHistoryStorage,
}

impl Wallet {
    pub fn new(id: u32, user: User, history_storage: TransactionHistoryStorage) -> Self {
        Self {
            id,
            user,
            history_storage,
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub async fn add_funds(
        &self,
        amount: i64,
        currency: &str,
        description: Option<&str>,
    ) -> Result<Transaction, String> {
        if amount <= 0 {
            return Err("Amount must be positive".to_string());
        }

        self.history_storage
            .add_transaction(self.id, "deposit", amount, currency, description)
            .await
    }

    pub async fn withdraw_funds(
        &self,
        amount: i64,
        currency: &str,
        description: Option<&str>,
    ) -> Result<Transaction, String> {
        if amount <= 0 {
            return Err("Amount must be positive".to_string());
        }

        self.history_storage
            .add_transaction(self.id, "withdrawal", -amount, currency, description)
            .await
    }

    pub async fn get_balance(&self, currency: &str) -> Result<i64, String> {
        self.history_storage
            .get_wallet_balance(self.id, currency)
            .await
    }

    pub async fn get_balances(&self) -> Result<Vec<WalletBalance>, String> {
        self.history_storage.get_wallet_balances(self.id).await
    }

    pub async fn get_total_owned(&self) -> Result<i64, String> {
        self.history_storage.get_wallet_total_owned(self.id).await
    }

    pub async fn get_history(&self, limit: Option<i64>) -> Result<Vec<Transaction>, String> {
        self.history_storage
            .get_wallet_history(self.id, limit)
            .await
    }
}
