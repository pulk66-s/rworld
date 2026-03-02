use crate::{Trade, TradeId, TradeSummary, UserId};
use sqlx::{PgPool, Row};
use std::future::Future;

pub trait TradeStorage: Send + Sync + Clone {
    /// Create a new trade
    fn create_trade(&self, trade: &Trade) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Get a trade by ID
    fn get_trade(&self, trade_id: TradeId) -> impl Future<Output = Result<Option<Trade>, String>> + Send;

    /// Update an existing trade
    fn update_trade(&self, trade: &Trade) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Get all trades for a user (both as initiator and recipient)
    fn get_user_trades(&self, user_id: UserId) -> impl Future<Output = Result<Vec<Trade>, String>> + Send;

    /// Get pending trades for a user (where they need to respond)
    fn get_pending_trades(&self, user_id: UserId) -> impl Future<Output = Result<Vec<Trade>, String>> + Send;

    /// Get trade history (completed, rejected, cancelled)
    fn get_trade_history(&self, user_id: UserId) -> impl Future<Output = Result<Vec<TradeSummary>, String>> + Send;

    /// Get active trade count between two users
    fn get_active_trade_count(&self, user1_id: UserId, user2_id: UserId) -> impl Future<Output = Result<i64, String>> + Send;
}

#[derive(Clone)]
pub struct PostgresTradeStorage {
    pool: PgPool,
}

impl PostgresTradeStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl TradeStorage for PostgresTradeStorage {
    async fn create_trade(&self, trade: &Trade) -> Result<Trade, String> {
        let result = sqlx::query_as::<_, Trade>(
            r#"
            INSERT INTO trades (
                initiator_id, recipient_id, status,
                initiator_cards, recipient_cards,
                initiator_approved, recipient_approved,
                last_modified_by, message,
                created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING *
            "#,
        )
        .bind(trade.initiator_id)
        .bind(trade.recipient_id)
        .bind(&trade.status)
        .bind(&trade.initiator_cards)
        .bind(&trade.recipient_cards)
        .bind(trade.initiator_approved)
        .bind(trade.recipient_approved)
        .bind(trade.last_modified_by)
        .bind(&trade.message)
        .bind(trade.created_at)
        .bind(trade.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to create trade: {}", e))?;

        Ok(result)
    }

    async fn get_trade(&self, trade_id: TradeId) -> Result<Option<Trade>, String> {
        let result = sqlx::query_as::<_, Trade>(
            r#"
            SELECT * FROM trades WHERE id = $1
            "#,
        )
        .bind(trade_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to get trade: {}", e))?;

        Ok(result)
    }

    async fn update_trade(&self, trade: &Trade) -> Result<Trade, String> {
        let result = sqlx::query_as::<_, Trade>(
            r#"
            UPDATE trades
            SET status = $2,
                initiator_cards = $3,
                recipient_cards = $4,
                initiator_approved = $5,
                recipient_approved = $6,
                last_modified_by = $7,
                message = $8,
                updated_at = $9
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(trade.id)
        .bind(&trade.status)
        .bind(&trade.initiator_cards)
        .bind(&trade.recipient_cards)
        .bind(trade.initiator_approved)
        .bind(trade.recipient_approved)
        .bind(trade.last_modified_by)
        .bind(&trade.message)
        .bind(trade.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to update trade: {}", e))?;

        Ok(result)
    }

    async fn get_user_trades(&self, user_id: UserId) -> Result<Vec<Trade>, String> {
        let trades = sqlx::query_as::<_, Trade>(
            r#"
            SELECT * FROM trades
            WHERE initiator_id = $1 OR recipient_id = $1
            ORDER BY updated_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get user trades: {}", e))?;

        Ok(trades)
    }

    async fn get_pending_trades(&self, user_id: UserId) -> Result<Vec<Trade>, String> {
        let trades = sqlx::query_as::<_, Trade>(
            r#"
            SELECT * FROM trades
            WHERE (initiator_id = $1 OR recipient_id = $1)
              AND (status = 'pending' OR status = 'counteroffered')
              AND (
                (initiator_id = $1 AND initiator_approved = false)
                OR (recipient_id = $1 AND recipient_approved = false)
              )
            ORDER BY updated_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get pending trades: {}", e))?;

        Ok(trades)
    }

    async fn get_trade_history(&self, user_id: UserId) -> Result<Vec<TradeSummary>, String> {
        let rows = sqlx::query(
            r#"
            SELECT 
                id, initiator_id, recipient_id, status,
                array_length(initiator_cards, 1) as initiator_card_count,
                array_length(recipient_cards, 1) as recipient_card_count,
                initiator_approved, recipient_approved,
                created_at, updated_at
            FROM trades
            WHERE (initiator_id = $1 OR recipient_id = $1)
              AND (status = 'completed' OR status = 'rejected' OR status = 'cancelled')
            ORDER BY updated_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get trade history: {}", e))?;

        let summaries = rows
            .into_iter()
            .map(|row| TradeSummary {
                id: row.get("id"),
                initiator_id: row.get("initiator_id"),
                recipient_id: row.get("recipient_id"),
                status: row.get("status"),
                initiator_card_count: row.get::<Option<i32>, _>("initiator_card_count").unwrap_or(0) as usize,
                recipient_card_count: row.get::<Option<i32>, _>("recipient_card_count").unwrap_or(0) as usize,
                initiator_approved: row.get("initiator_approved"),
                recipient_approved: row.get("recipient_approved"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            })
            .collect();

        Ok(summaries)
    }

    async fn get_active_trade_count(&self, user1_id: UserId, user2_id: UserId) -> Result<i64, String> {
        let result = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*)
            FROM trades
            WHERE ((initiator_id = $1 AND recipient_id = $2)
                   OR (initiator_id = $2 AND recipient_id = $1))
              AND (status = 'pending' OR status = 'counteroffered' OR status = 'approved')
            "#,
        )
        .bind(user1_id)
        .bind(user2_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to count active trades: {}", e))?;

        Ok(result)
    }
}
