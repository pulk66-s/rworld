use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
pub use user_svc::UserId;

// Domain Types
pub type WalletId = i64;
pub type TransactionId = i64;
pub type CoinId = i64;

/// Represents a coin type definition (dynamic, stored in database)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Coin {
    pub coin_id: CoinId,
    pub code: String,           // Unique identifier (e.g., "gold", "silver")
    pub name: String,            // Display name (e.g., "Gold Coins")
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub is_active: bool,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Represents a user's wallet with a single coin type balance
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Wallet {
    pub wallet_id: WalletId,
    pub user_id: UserId,
    pub coin_id: CoinId,
    pub balance: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Wallet with coin details embedded
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletWithCoin {
    pub wallet_id: WalletId,
    pub user_id: UserId,
    pub coin: Coin,
    pub balance: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Transaction types for wallet operations
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "transaction_type", rename_all = "lowercase")]
pub enum TransactionType {
    Add,
    Deduct,
    Transfer,
}

impl std::fmt::Display for TransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionType::Add => write!(f, "add"),
            TransactionType::Deduct => write!(f, "deduct"),
            TransactionType::Transfer => write!(f, "transfer"),
        }
    }
}

/// Transaction history record
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Transaction {
    pub transaction_id: TransactionId,
    pub wallet_id: WalletId,
    pub user_id: UserId,
    pub coin_id: CoinId,
    pub transaction_type: TransactionType,
    pub amount: i64,
    pub balance_before: i64,
    pub balance_after: i64,
    pub recipient_user_id: Option<UserId>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Transaction with coin details embedded
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionWithCoin {
    pub transaction_id: TransactionId,
    pub wallet_id: WalletId,
    pub user_id: UserId,
    pub coin: Coin,
    pub transaction_type: TransactionType,
    pub amount: i64,
    pub balance_before: i64,
    pub balance_after: i64,
    pub recipient_user_id: Option<UserId>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

// Request/Response DTOs

// Coin Management
#[derive(Debug, Deserialize)]
pub struct CreateCoinRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCoinRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub is_active: Option<bool>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct CoinResponse {
    pub coin: Coin,
}

#[derive(Debug, Serialize)]
pub struct CoinsListResponse {
    pub coins: Vec<Coin>,
}

// Wallet Management
#[derive(Debug, Deserialize)]
pub struct CreateWalletRequest {
    pub user_id: UserId,
    pub coin_id: CoinId,
}

#[derive(Debug, Deserialize)]
pub struct AddCoinsRequest {
    pub user_id: UserId,
    pub coin_id: CoinId,
    pub amount: i64,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeductCoinsRequest {
    pub user_id: UserId,
    pub coin_id: CoinId,
    pub amount: i64,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TransferCoinsRequest {
    pub from_user_id: UserId,
    pub to_user_id: UserId,
    pub coin_id: CoinId,
    pub amount: i64,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct WalletResponse {
    pub wallet: WalletWithCoin,
}

#[derive(Debug, Serialize)]
pub struct WalletBalancesResponse {
    pub user_id: UserId,
    pub balances: Vec<WalletBalance>,
}

#[derive(Debug, Serialize)]
pub struct WalletBalance {
    pub coin: Coin,
    pub balance: i64,
}

#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub transaction: TransactionWithCoin,
    pub wallet: WalletWithCoin,
}

#[derive(Debug, Serialize)]
pub struct TransactionHistoryResponse {
    pub user_id: UserId,
    pub transactions: Vec<TransactionWithCoin>,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct TransferResponse {
    pub sender_transaction: TransactionWithCoin,
    pub recipient_transaction: TransactionWithCoin,
    pub sender_wallet: WalletWithCoin,
    pub recipient_wallet: WalletWithCoin,
}
