use chrono::Utc;
use common::SQLConnector;

use crate::Transaction;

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

        // Create index for efficient wallet queries
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_transactions_wallet_id ON transactions(wallet_id)",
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
        .bind(Utc::now())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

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

    pub async fn get_wallet_balance(
        &self,
        wallet_id: u32,
        currency: &str,
    ) -> Result<i64, String> {
        let wallet_id = i64::from(wallet_id);

        let result: Option<(Option<i64>,)> = sqlx::query_as(
            "SELECT SUM(amount) FROM transactions WHERE wallet_id = $1 AND currency = $2",
        )
        .bind(wallet_id)
        .bind(currency)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result.and_then(|(sum,)| sum).unwrap_or(0))
    }
}
