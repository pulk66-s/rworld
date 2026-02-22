use chrono::Utc;
use common::SQLConnector;

use crate::Transaction;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WalletBalance {
    pub currency: String,
    pub balance: i64,
}

#[derive(Clone)]
pub struct TransactionHistoryStorage {
    db: SQLConnector,
}

impl TransactionHistoryStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    pub async fn ensure_schema(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS transactions (\
                id BIGSERIAL PRIMARY KEY,\
                wallet_id BIGINT NOT NULL,\
                transaction_type TEXT NOT NULL,\
                amount BIGINT NOT NULL,\
                currency TEXT NOT NULL,\
                description TEXT,\
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS wallet_balances (\
                wallet_id BIGINT NOT NULL,\
                currency TEXT NOT NULL,\
                balance BIGINT NOT NULL DEFAULT 0 CHECK (balance >= 0),\
                updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),\
                PRIMARY KEY(wallet_id, currency)\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_transactions_wallet_id ON transactions(wallet_id)",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_wallet_balances_wallet_id ON wallet_balances(wallet_id)",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query(
            "INSERT INTO wallet_balances (wallet_id, currency, balance, updated_at)\
             SELECT wallet_id, currency, SUM(amount), NOW()\
             FROM transactions\
             GROUP BY wallet_id, currency\
             ON CONFLICT (wallet_id, currency)\
             DO UPDATE SET balance = EXCLUDED.balance, updated_at = EXCLUDED.updated_at",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    pub async fn add_transaction(
        &self,
        wallet_id: u32,
        transaction_type: &str,
        amount: i64,
        currency: &str,
        description: Option<&str>,
    ) -> Result<Transaction, String> {
        let wallet_id = i64::from(wallet_id);
        let now = Utc::now();
        let mut tx = self.db.pool().begin().await.map_err(|e| e.to_string())?;

        if amount < 0 {
            let maybe_updated: Option<(i64,)> = sqlx::query_as(
                "UPDATE wallet_balances\
                 SET balance = balance + $3, updated_at = $4\
                 WHERE wallet_id = $1 AND currency = $2 AND balance + $3 >= 0\
                 RETURNING balance",
            )
            .bind(wallet_id)
            .bind(currency)
            .bind(amount)
            .bind(now)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

            if maybe_updated.is_none() {
                return Err("Insufficient funds".to_string());
            }
        } else {
            sqlx::query(
                "INSERT INTO wallet_balances (wallet_id, currency, balance, updated_at)\
                 VALUES ($1, $2, $3, $4)\
                 ON CONFLICT (wallet_id, currency)\
                 DO UPDATE SET\
                    balance = wallet_balances.balance + EXCLUDED.balance,\
                    updated_at = EXCLUDED.updated_at",
            )
            .bind(wallet_id)
            .bind(currency)
            .bind(amount)
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        }

        let row = sqlx::query_as::<_, Transaction>(
            "INSERT INTO transactions (wallet_id, transaction_type, amount, currency, description, created_at)\
             VALUES ($1, $2, $3, $4, $5, $6)\
             RETURNING id, wallet_id, transaction_type, amount, currency, description, created_at",
        )
        .bind(wallet_id)
        .bind(transaction_type)
        .bind(amount)
        .bind(currency)
        .bind(description)
        .bind(now)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

        tx.commit().await.map_err(|e| e.to_string())?;

        Ok(row)
    }

    pub async fn get_wallet_history(
        &self,
        wallet_id: u32,
        limit: Option<i64>,
    ) -> Result<Vec<Transaction>, String> {
        let wallet_id = i64::from(wallet_id);
        let limit = limit.unwrap_or(100);

        let rows = sqlx::query_as::<_, Transaction>(
            "SELECT id, wallet_id, transaction_type, amount, currency, description, created_at\
             FROM transactions\
             WHERE wallet_id = $1\
             ORDER BY created_at DESC, id DESC\
             LIMIT $2",
        )
        .bind(wallet_id)
        .bind(limit)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(rows)
    }

    pub async fn get_transaction(&self, id: u32) -> Result<Option<Transaction>, String> {
        let id = i64::from(id);

        let row = sqlx::query_as::<_, Transaction>(
            "SELECT id, wallet_id, transaction_type, amount, currency, description, created_at\
             FROM transactions\
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(row)
    }

    pub async fn get_wallet_balance(&self, wallet_id: u32, currency: &str) -> Result<i64, String> {
        let wallet_id = i64::from(wallet_id);

        let result: Option<(i64,)> = sqlx::query_as(
            "SELECT balance FROM wallet_balances WHERE wallet_id = $1 AND currency = $2",
        )
        .bind(wallet_id)
        .bind(currency)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result.map(|(balance,)| balance).unwrap_or(0))
    }

    pub async fn get_wallet_balances(&self, wallet_id: u32) -> Result<Vec<WalletBalance>, String> {
        let wallet_id = i64::from(wallet_id);

        let rows = sqlx::query_as::<_, WalletBalance>(
            "SELECT currency, balance\
             FROM wallet_balances\
             WHERE wallet_id = $1\
             ORDER BY currency ASC",
        )
        .bind(wallet_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(rows)
    }

    pub async fn get_wallet_total_owned(&self, wallet_id: u32) -> Result<i64, String> {
        let wallet_id = i64::from(wallet_id);

        let result: Option<(Option<i64>,)> =
            sqlx::query_as("SELECT SUM(balance) FROM wallet_balances WHERE wallet_id = $1")
                .bind(wallet_id)
                .fetch_optional(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

        Ok(result.and_then(|(sum,)| sum).unwrap_or(0))
    }
}
