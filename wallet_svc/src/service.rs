use crate::storage::{CoinStorage, TransactionInsert, WalletStorage, WalletStorageError};
use crate::wallet::*;

#[derive(Debug)]
pub enum WalletServiceError {
    StorageError(WalletStorageError),
    InsufficientBalance,
    InvalidAmount,
    SameUserTransfer,
    WalletNotFound,
    CoinNotFound,
    DuplicateCoinCode,
}

impl std::fmt::Display for WalletServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WalletServiceError::StorageError(e) => write!(f, "Storage error: {}", e),
            WalletServiceError::InsufficientBalance => write!(f, "Insufficient balance"),
            WalletServiceError::InvalidAmount => write!(f, "Amount must be greater than 0"),
            WalletServiceError::SameUserTransfer => write!(f, "Cannot transfer to the same user"),
            WalletServiceError::WalletNotFound => write!(f, "Wallet not found"),
            WalletServiceError::CoinNotFound => write!(f, "Coin not found"),
            WalletServiceError::DuplicateCoinCode => write!(f, "Coin code already exists"),
        }
    }
}

impl std::error::Error for WalletServiceError {}

impl From<WalletStorageError> for WalletServiceError {
    fn from(err: WalletStorageError) -> Self {
        match err {
            WalletStorageError::CoinNotFound => WalletServiceError::CoinNotFound,
            WalletStorageError::DuplicateCoinCode => WalletServiceError::DuplicateCoinCode,
            _ => WalletServiceError::StorageError(err),
        }
    }
}

pub type WalletServiceResult<T> = Result<T, WalletServiceError>;

#[async_trait::async_trait]
pub trait CoinServiceTrait: Send + Sync {
    async fn create_coin(&self, code: &str, name: &str, description: Option<&str>, icon_url: Option<&str>, display_order: i32) -> WalletServiceResult<Coin>;
    async fn get_coin(&self, coin_id: CoinId) -> WalletServiceResult<Option<Coin>>;
    async fn get_coin_by_code(&self, code: &str) -> WalletServiceResult<Option<Coin>>;
    async fn list_coins(&self, include_inactive: bool) -> WalletServiceResult<Vec<Coin>>;
    async fn update_coin(&self, coin_id: CoinId, name: Option<&str>, description: Option<&str>, icon_url: Option<&str>, is_active: Option<bool>, display_order: Option<i32>) -> WalletServiceResult<Coin>;
    async fn deactivate_coin(&self, coin_id: CoinId) -> WalletServiceResult<Coin>;
    async fn delete_coin(&self, coin_id: CoinId) -> WalletServiceResult<()>;
}

#[async_trait::async_trait]
pub trait WalletServiceTrait: Send + Sync {
    async fn create_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletServiceResult<WalletWithCoin>;
    async fn get_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletServiceResult<Option<WalletWithCoin>>;
    async fn get_user_balances(&self, user_id: UserId) -> WalletServiceResult<Vec<WalletBalance>>;
    async fn add_coins(&self, user_id: UserId, coin_id: CoinId, amount: i64, description: Option<String>) -> WalletServiceResult<(TransactionWithCoin, WalletWithCoin)>;
    async fn deduct_coins(&self, user_id: UserId, coin_id: CoinId, amount: i64, description: Option<String>) -> WalletServiceResult<(TransactionWithCoin, WalletWithCoin)>;
    async fn transfer_coins(&self, from_user_id: UserId, to_user_id: UserId, coin_id: CoinId, amount: i64, description: Option<String>) -> WalletServiceResult<(TransactionWithCoin, TransactionWithCoin, WalletWithCoin, WalletWithCoin)>;
    async fn get_transaction_history(&self, user_id: UserId, limit: i64, offset: i64) -> WalletServiceResult<(Vec<TransactionWithCoin>, i64)>;
}

#[derive(Clone)]
pub struct WalletService<S: WalletStorage + CoinStorage> {
    storage: S,
}

impl<S: WalletStorage + CoinStorage> WalletService<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    async fn get_coin_or_error(&self, coin_id: CoinId) -> WalletServiceResult<Coin> {
        self.storage.get_coin_by_id(coin_id)
            .await?
            .ok_or(WalletServiceError::CoinNotFound)
    }

    async fn get_wallet_with_coin_or_error(&self, user_id: UserId, coin_id: CoinId) -> WalletServiceResult<WalletWithCoin> {
        self.storage.get_wallet_with_coin(user_id, coin_id)
            .await?
            .ok_or(WalletServiceError::WalletNotFound)
    }
}

#[async_trait::async_trait]
impl<S: WalletStorage + CoinStorage> CoinServiceTrait for WalletService<S> {
    async fn create_coin(&self, code: &str, name: &str, description: Option<&str>, icon_url: Option<&str>, display_order: i32) -> WalletServiceResult<Coin> {
        let coin = self.storage.create_coin(code, name, description, icon_url, display_order).await?;
        Ok(coin)
    }

    async fn get_coin(&self, coin_id: CoinId) -> WalletServiceResult<Option<Coin>> {
        let coin = self.storage.get_coin_by_id(coin_id).await?;
        Ok(coin)
    }

    async fn get_coin_by_code(&self, code: &str) -> WalletServiceResult<Option<Coin>> {
        let coin = self.storage.get_coin_by_code(code).await?;
        Ok(coin)
    }

    async fn list_coins(&self, include_inactive: bool) -> WalletServiceResult<Vec<Coin>> {
        let coins = self.storage.list_coins(include_inactive).await?;
        Ok(coins)
    }

    async fn update_coin(&self, coin_id: CoinId, name: Option<&str>, description: Option<&str>, icon_url: Option<&str>, is_active: Option<bool>, display_order: Option<i32>) -> WalletServiceResult<Coin> {
        let coin = self.storage.update_coin(coin_id, name, description, icon_url, is_active, display_order).await?;
        Ok(coin)
    }

    async fn deactivate_coin(&self, coin_id: CoinId) -> WalletServiceResult<Coin> {
        let coin = self.storage.update_coin(coin_id, None, None, None, Some(false), None).await?;
        Ok(coin)
    }

    async fn delete_coin(&self, coin_id: CoinId) -> WalletServiceResult<()> {
        self.storage.delete_coin(coin_id).await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl<S: WalletStorage + CoinStorage> WalletServiceTrait for WalletService<S> {
    async fn create_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletServiceResult<WalletWithCoin> {
        // Verify coin exists
        let coin = self.get_coin_or_error(coin_id).await?;

        let wallet = self.storage.create_wallet(user_id, coin_id).await?;
        
        Ok(WalletWithCoin {
            wallet_id: wallet.wallet_id,
            user_id: wallet.user_id,
            coin,
            balance: wallet.balance,
            created_at: wallet.created_at,
            updated_at: wallet.updated_at,
        })
    }

    async fn get_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletServiceResult<Option<WalletWithCoin>> {
        let wallet = self.storage.get_wallet_with_coin(user_id, coin_id).await?;
        Ok(wallet)
    }

    async fn get_user_balances(&self, user_id: UserId) -> WalletServiceResult<Vec<WalletBalance>> {
        let wallets = self.storage.get_user_wallets_with_coins(user_id).await?;
        
        let balances = wallets
            .into_iter()
            .map(|w| WalletBalance {
                coin: w.coin,
                balance: w.balance,
            })
            .collect();

        Ok(balances)
    }

    async fn add_coins(&self, user_id: UserId, coin_id: CoinId, amount: i64, description: Option<String>) -> WalletServiceResult<(TransactionWithCoin, WalletWithCoin)> {
        if amount <= 0 {
            return Err(WalletServiceError::InvalidAmount);
        }

        // Verify coin exists
        let coin = self.get_coin_or_error(coin_id).await?;

        // Get or create wallet
        let wallet = self.storage.get_or_create_wallet(user_id, coin_id).await?;

        // Calculate new balance
        let balance_before = wallet.balance;
        let balance_after = balance_before + amount;

        // Update balance
        let updated_wallet = self.storage.update_balance(wallet.wallet_id, balance_after).await?;

        // Record transaction
        let transaction = self.storage.add_transaction(TransactionInsert {
            wallet_id: wallet.wallet_id,
            user_id,
            coin_id,
            transaction_type: TransactionType::Add,
            amount,
            balance_before,
            balance_after,
            recipient_user_id: None,
            description,
        }).await?;

        let wallet_with_coin = WalletWithCoin {
            wallet_id: updated_wallet.wallet_id,
            user_id: updated_wallet.user_id,
            coin: coin.clone(),
            balance: updated_wallet.balance,
            created_at: updated_wallet.created_at,
            updated_at: updated_wallet.updated_at,
        };

        let transaction_with_coin = TransactionWithCoin {
            transaction_id: transaction.transaction_id,
            wallet_id: transaction.wallet_id,
            user_id: transaction.user_id,
            coin,
            transaction_type: transaction.transaction_type,
            amount: transaction.amount,
            balance_before: transaction.balance_before,
            balance_after: transaction.balance_after,
            recipient_user_id: transaction.recipient_user_id,
            description: transaction.description,
            created_at: transaction.created_at,
        };

        Ok((transaction_with_coin, wallet_with_coin))
    }

    async fn deduct_coins(&self, user_id: UserId, coin_id: CoinId, amount: i64, description: Option<String>) -> WalletServiceResult<(TransactionWithCoin, WalletWithCoin)> {
        if amount <= 0 {
            return Err(WalletServiceError::InvalidAmount);
        }

        // Get wallet
        let wallet_with_coin = self.get_wallet_with_coin_or_error(user_id, coin_id).await?;
        let wallet = self.storage.get_wallet(user_id, coin_id).await?.ok_or(WalletServiceError::WalletNotFound)?;

        // Check sufficient balance
        if wallet.balance < amount {
            return Err(WalletServiceError::InsufficientBalance);
        }

        // Calculate new balance
        let balance_before = wallet.balance;
        let balance_after = balance_before - amount;

        // Update balance
        let updated_wallet = self.storage.update_balance(wallet.wallet_id, balance_after).await?;

        // Record transaction
        let transaction = self.storage.add_transaction(TransactionInsert {
            wallet_id: wallet.wallet_id,
            user_id,
            coin_id,
            transaction_type: TransactionType::Deduct,
            amount,
            balance_before,
            balance_after,
            recipient_user_id: None,
            description,
        }).await?;

        let updated_wallet_with_coin = WalletWithCoin {
            wallet_id: updated_wallet.wallet_id,
            user_id: updated_wallet.user_id,
            coin: wallet_with_coin.coin.clone(),
            balance: updated_wallet.balance,
            created_at: updated_wallet.created_at,
            updated_at: updated_wallet.updated_at,
        };

        let transaction_with_coin = TransactionWithCoin {
            transaction_id: transaction.transaction_id,
            wallet_id: transaction.wallet_id,
            user_id: transaction.user_id,
            coin: wallet_with_coin.coin,
            transaction_type: transaction.transaction_type,
            amount: transaction.amount,
            balance_before: transaction.balance_before,
            balance_after: transaction.balance_after,
            recipient_user_id: transaction.recipient_user_id,
            description: transaction.description,
            created_at: transaction.created_at,
        };

        Ok((transaction_with_coin, updated_wallet_with_coin))
    }

    async fn transfer_coins(&self, from_user_id: UserId, to_user_id: UserId, coin_id: CoinId, amount: i64, description: Option<String>) -> WalletServiceResult<(TransactionWithCoin, TransactionWithCoin, WalletWithCoin, WalletWithCoin)> {
        if amount <= 0 {
            return Err(WalletServiceError::InvalidAmount);
        }

        if from_user_id == to_user_id {
            return Err(WalletServiceError::SameUserTransfer);
        }

        // Get coin
        let coin = self.get_coin_or_error(coin_id).await?;

        // Get sender wallet
        let sender_wallet = self.storage.get_wallet(from_user_id, coin_id).await?
            .ok_or(WalletServiceError::WalletNotFound)?;

        // Check sufficient balance
        if sender_wallet.balance < amount {
            return Err(WalletServiceError::InsufficientBalance);
        }

        // Get or create recipient wallet
        let recipient_wallet = self.storage.get_or_create_wallet(to_user_id, coin_id).await?;

        // Deduct from sender
        let sender_balance_before = sender_wallet.balance;
        let sender_balance_after = sender_balance_before - amount;
        let updated_sender_wallet = self.storage.update_balance(sender_wallet.wallet_id, sender_balance_after).await?;

        // Add to recipient
        let recipient_balance_before = recipient_wallet.balance;
        let recipient_balance_after = recipient_balance_before + amount;
        let updated_recipient_wallet = self.storage.update_balance(recipient_wallet.wallet_id, recipient_balance_after).await?;

        // Record sender transaction
        let sender_transaction = self.storage.add_transaction(TransactionInsert {
            wallet_id: sender_wallet.wallet_id,
            user_id: from_user_id,
            coin_id,
            transaction_type: TransactionType::Transfer,
            amount,
            balance_before: sender_balance_before,
            balance_after: sender_balance_after,
            recipient_user_id: Some(to_user_id),
            description: description.clone(),
        }).await?;

        // Record recipient transaction
        let recipient_transaction = self.storage.add_transaction(TransactionInsert {
            wallet_id: recipient_wallet.wallet_id,
            user_id: to_user_id,
            coin_id,
            transaction_type: TransactionType::Transfer,
            amount,
            balance_before: recipient_balance_before,
            balance_after: recipient_balance_after,
            recipient_user_id: Some(from_user_id),
            description,
        }).await?;

        let sender_wallet_with_coin = WalletWithCoin {
            wallet_id: updated_sender_wallet.wallet_id,
            user_id: updated_sender_wallet.user_id,
            coin: coin.clone(),
            balance: updated_sender_wallet.balance,
            created_at: updated_sender_wallet.created_at,
            updated_at: updated_sender_wallet.updated_at,
        };

        let recipient_wallet_with_coin = WalletWithCoin {
            wallet_id: updated_recipient_wallet.wallet_id,
            user_id: updated_recipient_wallet.user_id,
            coin: coin.clone(),
            balance: updated_recipient_wallet.balance,
            created_at: updated_recipient_wallet.created_at,
            updated_at: updated_recipient_wallet.updated_at,
        };

        let sender_tx_with_coin = TransactionWithCoin {
            transaction_id: sender_transaction.transaction_id,
            wallet_id: sender_transaction.wallet_id,
            user_id: sender_transaction.user_id,
            coin: coin.clone(),
            transaction_type: sender_transaction.transaction_type,
            amount: sender_transaction.amount,
            balance_before: sender_transaction.balance_before,
            balance_after: sender_transaction.balance_after,
            recipient_user_id: sender_transaction.recipient_user_id,
            description: sender_transaction.description,
            created_at: sender_transaction.created_at,
        };

        let recipient_tx_with_coin = TransactionWithCoin {
            transaction_id: recipient_transaction.transaction_id,
            wallet_id: recipient_transaction.wallet_id,
            user_id: recipient_transaction.user_id,
            coin,
            transaction_type: recipient_transaction.transaction_type,
            amount: recipient_transaction.amount,
            balance_before: recipient_transaction.balance_before,
            balance_after: recipient_transaction.balance_after,
            recipient_user_id: recipient_transaction.recipient_user_id,
            description: recipient_transaction.description,
            created_at: recipient_transaction.created_at,
        };

        Ok((sender_tx_with_coin, recipient_tx_with_coin, sender_wallet_with_coin, recipient_wallet_with_coin))
    }

    async fn get_transaction_history(&self, user_id: UserId, limit: i64, offset: i64) -> WalletServiceResult<(Vec<TransactionWithCoin>, i64)> {
        let transactions = self.storage.get_transaction_history_with_coins(user_id, limit, offset).await?;
        let total = self.storage.get_transaction_count(user_id).await?;
        Ok((transactions, total))
    }
}
