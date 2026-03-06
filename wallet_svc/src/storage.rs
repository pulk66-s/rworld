use crate::wallet::*;
use sqlx::{PgPool, Row};

#[derive(Debug)]
pub enum WalletStorageError {
    DatabaseError(sqlx::Error),
    WalletNotFound,
    CoinNotFound,
    InsufficientBalance,
    InvalidAmount,
    DuplicateCoinCode,
}

impl std::fmt::Display for WalletStorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WalletStorageError::DatabaseError(e) => write!(f, "Database error: {}", e),
            WalletStorageError::WalletNotFound => write!(f, "Wallet not found"),
            WalletStorageError::CoinNotFound => write!(f, "Coin not found"),
            WalletStorageError::InsufficientBalance => write!(f, "Insufficient balance"),
            WalletStorageError::InvalidAmount => write!(f, "Invalid amount"),
            WalletStorageError::DuplicateCoinCode => write!(f, "Coin code already exists"),
        }
    }
}

impl std::error::Error for WalletStorageError {}

impl From<sqlx::Error> for WalletStorageError {
    fn from(err: sqlx::Error) -> Self {
        WalletStorageError::DatabaseError(err)
    }
}

pub type WalletStorageResult<T> = Result<T, WalletStorageError>;

// Coin Storage Trait
#[async_trait::async_trait]
pub trait CoinStorage: Send + Sync {
    async fn create_coin(&self, code: &str, name: &str, description: Option<&str>, icon_url: Option<&str>, display_order: i32) -> WalletStorageResult<Coin>;
    async fn get_coin_by_id(&self, coin_id: CoinId) -> WalletStorageResult<Option<Coin>>;
    async fn get_coin_by_code(&self, code: &str) -> WalletStorageResult<Option<Coin>>;
    async fn list_coins(&self, include_inactive: bool) -> WalletStorageResult<Vec<Coin>>;
    async fn update_coin(&self, coin_id: CoinId, name: Option<&str>, description: Option<&str>, icon_url: Option<&str>, is_active: Option<bool>, display_order: Option<i32>) -> WalletStorageResult<Coin>;
    async fn delete_coin(&self, coin_id: CoinId) -> WalletStorageResult<()>;
}

// Wallet Storage Trait
#[async_trait::async_trait]
pub trait WalletStorage: Send + Sync {
    async fn create_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Wallet>;
    async fn get_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Option<Wallet>>;
    async fn get_wallet_with_coin(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Option<WalletWithCoin>>;
    async fn get_or_create_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Wallet>;
    async fn get_user_wallets(&self, user_id: UserId) -> WalletStorageResult<Vec<Wallet>>;
    async fn get_user_wallets_with_coins(&self, user_id: UserId) -> WalletStorageResult<Vec<WalletWithCoin>>;
    async fn update_balance(&self, wallet_id: WalletId, new_balance: i64) -> WalletStorageResult<Wallet>;
    async fn add_transaction(&self, transaction: TransactionInsert) -> WalletStorageResult<Transaction>;
    async fn get_transaction_history_with_coins(&self, user_id: UserId, limit: i64, offset: i64) -> WalletStorageResult<Vec<TransactionWithCoin>>;
    async fn get_transaction_count(&self, user_id: UserId) -> WalletStorageResult<i64>;
}

pub struct TransactionInsert {
    pub wallet_id: WalletId,
    pub user_id: UserId,
    pub coin_id: CoinId,
    pub transaction_type: TransactionType,
    pub amount: i64,
    pub balance_before: i64,
    pub balance_after: i64,
    pub recipient_user_id: Option<UserId>,
    pub description: Option<String>,
}

#[derive(Clone)]
pub struct PostgresWalletStorage {
    pool: PgPool,
}

impl PostgresWalletStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

// Coin Storage Implementation
#[async_trait::async_trait]
impl CoinStorage for PostgresWalletStorage {
    async fn create_coin(&self, code: &str, name: &str, description: Option<&str>, icon_url: Option<&str>, display_order: i32) -> WalletStorageResult<Coin> {
        let coin = sqlx::query_as::<_, Coin>(
            r#"
            INSERT INTO coins (code, name, description, icon_url, display_order)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING coin_id, code, name, description, icon_url, is_active, display_order, created_at, updated_at
            "#
        )
        .bind(code)
        .bind(name)
        .bind(description)
        .bind(icon_url)
        .bind(display_order)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if let sqlx::Error::Database(db_err) = &e {
                if db_err.is_unique_violation() {
                    return WalletStorageError::DuplicateCoinCode;
                }
            }
            WalletStorageError::from(e)
        })?;

        Ok(coin)
    }

    async fn get_coin_by_id(&self, coin_id: CoinId) -> WalletStorageResult<Option<Coin>> {
        let coin = sqlx::query_as::<_, Coin>(
            r#"
            SELECT coin_id, code, name, description, icon_url, is_active, display_order, created_at, updated_at
            FROM coins
            WHERE coin_id = $1
            "#
        )
        .bind(coin_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(coin)
    }

    async fn get_coin_by_code(&self, code: &str) -> WalletStorageResult<Option<Coin>> {
        let coin = sqlx::query_as::<_, Coin>(
            r#"
            SELECT coin_id, code, name, description, icon_url, is_active, display_order, created_at, updated_at
            FROM coins
            WHERE code = $1
            "#
        )
        .bind(code)
        .fetch_optional(&self.pool)
        .await?;

        Ok(coin)
    }

    async fn list_coins(&self, include_inactive: bool) -> WalletStorageResult<Vec<Coin>> {
        let coins = if include_inactive {
            sqlx::query_as::<_, Coin>(
                r#"
                SELECT coin_id, code, name, description, icon_url, is_active, display_order, created_at, updated_at
                FROM coins
                ORDER BY display_order, code
                "#
            )
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, Coin>(
                r#"
                SELECT coin_id, code, name, description, icon_url, is_active, display_order, created_at, updated_at
                FROM coins
                WHERE is_active = true
                ORDER BY display_order, code
                "#
            )
            .fetch_all(&self.pool)
            .await?
        };

        Ok(coins)
    }

    async fn update_coin(&self, coin_id: CoinId, name: Option<&str>, description: Option<&str>, icon_url: Option<&str>, is_active: Option<bool>, display_order: Option<i32>) -> WalletStorageResult<Coin> {
        let coin = sqlx::query_as::<_, Coin>(
            r#"
            UPDATE coins
            SET 
                name = COALESCE($2, name),
                description = COALESCE($3, description),
                icon_url = COALESCE($4, icon_url),
                is_active = COALESCE($5, is_active),
                display_order = COALESCE($6, display_order)
            WHERE coin_id = $1
            RETURNING coin_id, code, name, description, icon_url, is_active, display_order, created_at, updated_at
            "#
        )
        .bind(coin_id)
        .bind(name)
        .bind(description)
        .bind(icon_url)
        .bind(is_active)
        .bind(display_order)
        .fetch_one(&self.pool)
        .await?;

        Ok(coin)
    }

    async fn delete_coin(&self, coin_id: CoinId) -> WalletStorageResult<()> {
        sqlx::query("DELETE FROM coins WHERE coin_id = $1")
            .bind(coin_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// Wallet Storage Implementation
#[async_trait::async_trait]
impl WalletStorage for PostgresWalletStorage {
    async fn create_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Wallet> {
        let wallet = sqlx::query_as::<_, Wallet>(
            r#"
            INSERT INTO wallets (user_id, coin_id, balance)
            VALUES ($1, $2, 0)
            RETURNING wallet_id, user_id, coin_id, balance, created_at, updated_at
            "#
        )
        .bind(user_id)
        .bind(coin_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(wallet)
    }

    async fn get_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Option<Wallet>> {
        let wallet = sqlx::query_as::<_, Wallet>(
            r#"
            SELECT wallet_id, user_id, coin_id, balance, created_at, updated_at
            FROM wallets
            WHERE user_id = $1 AND coin_id = $2
            "#
        )
        .bind(user_id)
        .bind(coin_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(wallet)
    }

    async fn get_wallet_with_coin(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Option<WalletWithCoin>> {
        let result = sqlx::query(
            r#"
            SELECT 
                w.wallet_id, w.user_id, w.coin_id, w.balance, w.created_at, w.updated_at,
                c.coin_id, c.code, c.name, c.description, c.icon_url, c.is_active, c.display_order, c.created_at, c.updated_at
            FROM wallets w
            JOIN coins c ON w.coin_id = c.coin_id
            WHERE w.user_id = $1 AND w.coin_id = $2
            "#
        )
        .bind(user_id)
        .bind(coin_id)
        .fetch_optional(&self.pool)
        .await?;

        let wallet_with_coin = result.map(|row| {
            WalletWithCoin {
                wallet_id: row.get("wallet_id"),
                user_id: row.get("user_id"),
                coin: Coin {
                    coin_id: row.get(6),
                    code: row.get(7),
                    name: row.get(8),
                    description: row.get(9),
                    icon_url: row.get(10),
                    is_active: row.get(11),
                    display_order: row.get(12),
                    created_at: row.get(13),
                    updated_at: row.get(14),
                },
                balance: row.get("balance"),
                created_at: row.get(4),
                updated_at: row.get(5),
            }
        });

        Ok(wallet_with_coin)
    }

    async fn get_or_create_wallet(&self, user_id: UserId, coin_id: CoinId) -> WalletStorageResult<Wallet> {
        if let Some(wallet) = self.get_wallet(user_id, coin_id).await? {
            return Ok(wallet);
        }

        self.create_wallet(user_id, coin_id).await
    }

    async fn get_user_wallets(&self, user_id: UserId) -> WalletStorageResult<Vec<Wallet>> {
        let wallets = sqlx::query_as::<_, Wallet>(
            r#"
            SELECT wallet_id, user_id, coin_id, balance, created_at, updated_at
            FROM wallets
            WHERE user_id = $1
            ORDER BY coin_id
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(wallets)
    }

    async fn get_user_wallets_with_coins(&self, user_id: UserId) -> WalletStorageResult<Vec<WalletWithCoin>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                w.wallet_id, w.user_id, w.coin_id, w.balance, w.created_at, w.updated_at,
                c.coin_id, c.code, c.name, c.description, c.icon_url, c.is_active, c.display_order, c.created_at, c.updated_at
            FROM wallets w
            JOIN coins c ON w.coin_id = c.coin_id
            WHERE w.user_id = $1
            ORDER BY c.display_order, c.code
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let wallets = rows.into_iter().map(|row| {
            WalletWithCoin {
                wallet_id: row.get("wallet_id"),
                user_id: row.get("user_id"),
                coin: Coin {
                    coin_id: row.get(6),
                    code: row.get(7),
                    name: row.get(8),
                    description: row.get(9),
                    icon_url: row.get(10),
                    is_active: row.get(11),
                    display_order: row.get(12),
                    created_at: row.get(13),
                    updated_at: row.get(14),
                },
                balance: row.get("balance"),
                created_at: row.get(4),
                updated_at: row.get(5),
            }
        }).collect();

        Ok(wallets)
    }

    async fn update_balance(&self, wallet_id: WalletId, new_balance: i64) -> WalletStorageResult<Wallet> {
        let wallet = sqlx::query_as::<_, Wallet>(
            r#"
            UPDATE wallets
            SET balance = $2
            WHERE wallet_id = $1
            RETURNING wallet_id, user_id, coin_id, balance, created_at, updated_at
            "#
        )
        .bind(wallet_id)
        .bind(new_balance)
        .fetch_one(&self.pool)
        .await?;

        Ok(wallet)
    }

    async fn add_transaction(&self, transaction: TransactionInsert) -> WalletStorageResult<Transaction> {
        let tx = sqlx::query_as::<_, Transaction>(
            r#"
            INSERT INTO transactions (
                wallet_id, user_id, coin_id, transaction_type,
                amount, balance_before, balance_after, recipient_user_id, description
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING transaction_id, wallet_id, user_id, coin_id, transaction_type,
                      amount, balance_before, balance_after, recipient_user_id, description, created_at
            "#
        )
        .bind(transaction.wallet_id)
        .bind(transaction.user_id)
        .bind(transaction.coin_id)
        .bind(&transaction.transaction_type)
        .bind(transaction.amount)
        .bind(transaction.balance_before)
        .bind(transaction.balance_after)
        .bind(transaction.recipient_user_id)
        .bind(&transaction.description)
        .fetch_one(&self.pool)
        .await?;

        Ok(tx)
    }

    async fn get_transaction_history_with_coins(&self, user_id: UserId, limit: i64, offset: i64) -> WalletStorageResult<Vec<TransactionWithCoin>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                t.transaction_id, t.wallet_id, t.user_id, t.coin_id, t.transaction_type,
                t.amount, t.balance_before, t.balance_after, t.recipient_user_id, t.description, t.created_at,
                c.coin_id, c.code, c.name, c.description, c.icon_url, c.is_active, c.display_order, c.created_at, c.updated_at
            FROM transactions t
            JOIN coins c ON t.coin_id = c.coin_id
            WHERE t.user_id = $1 OR t.recipient_user_id = $1
            ORDER BY t.created_at DESC
            LIMIT $2 OFFSET $3
            "#
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let transactions = rows.into_iter().map(|row| {
            TransactionWithCoin {
                transaction_id: row.get("transaction_id"),
                wallet_id: row.get("wallet_id"),
                user_id: row.get("user_id"),
                coin: Coin {
                    coin_id: row.get(11),
                    code: row.get(12),
                    name: row.get(13),
                    description: row.get(14),
                    icon_url: row.get(15),
                    is_active: row.get(16),
                    display_order: row.get(17),
                    created_at: row.get(18),
                    updated_at: row.get(19),
                },
                transaction_type: row.get("transaction_type"),
                amount: row.get("amount"),
                balance_before: row.get("balance_before"),
                balance_after: row.get("balance_after"),
                recipient_user_id: row.get("recipient_user_id"),
                description: row.get(9),
                created_at: row.get(10),
            }
        }).collect();

        Ok(transactions)
    }

    async fn get_transaction_count(&self, user_id: UserId) -> WalletStorageResult<i64> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM transactions
            WHERE user_id = $1 OR recipient_user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }
}
