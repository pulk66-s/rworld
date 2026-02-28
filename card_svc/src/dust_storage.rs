use common::SQLConnector;
use serde::{Deserialize, Serialize};

pub type UserId = i64;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserDust {
    pub user_id: i64,
    pub dust_amount: i64,
}

#[derive(Clone)]
pub struct DustStorage {
    db: SQLConnector,
}

impl DustStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    pub async fn ensure_schema(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS user_dust (\
                user_id BIGINT PRIMARY KEY,\
                dust_amount BIGINT NOT NULL DEFAULT 0\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    /// Get user's dust amount
    pub async fn get_dust(&self, user_id: UserId) -> Result<i64, String> {
        let result = sqlx::query_scalar::<_, i64>(
            "SELECT dust_amount FROM user_dust WHERE user_id = $1"
        )
        .bind(user_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result.unwrap_or(0))
    }

    /// Add dust to user's balance
    pub async fn add_dust(&self, user_id: UserId, amount: i64) -> Result<i64, String> {
        if amount <= 0 {
            return Err("Amount must be positive".to_string());
        }

        let result = sqlx::query_scalar::<_, i64>(
            "INSERT INTO user_dust (user_id, dust_amount) \
             VALUES ($1, $2) \
             ON CONFLICT (user_id) \
             DO UPDATE SET dust_amount = user_dust.dust_amount + $2 \
             RETURNING dust_amount"
        )
        .bind(user_id)
        .bind(amount)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result)
    }

    /// Subtract dust from user's balance
    pub async fn subtract_dust(&self, user_id: UserId, amount: i64) -> Result<i64, String> {
        if amount <= 0 {
            return Err("Amount must be positive".to_string());
        }

        let current = self.get_dust(user_id).await?;
        if current < amount {
            return Err(format!("Insufficient dust. Have: {}, Need: {}", current, amount));
        }

        let result = sqlx::query_scalar::<_, i64>(
            "UPDATE user_dust SET dust_amount = dust_amount - $1 \
             WHERE user_id = $2 \
             RETURNING dust_amount"
        )
        .bind(amount)
        .bind(user_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result)
    }

    /// Set user's dust amount (admin function)
    pub async fn set_dust(&self, user_id: UserId, amount: i64) -> Result<i64, String> {
        let result = sqlx::query_scalar::<_, i64>(
            "INSERT INTO user_dust (user_id, dust_amount) \
             VALUES ($1, $2) \
             ON CONFLICT (user_id) \
             DO UPDATE SET dust_amount = $2 \
             RETURNING dust_amount"
        )
        .bind(user_id)
        .bind(amount)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result)
    }
}
