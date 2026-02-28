use crate::{Card, DailyDrop, UserId, DropId};
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use std::future::Future;

pub trait DailyDropStorage: Send + Sync {
    /// Get all available cards
    fn get_all_cards(&self) -> impl Future<Output = Result<Vec<Card>, String>> + Send;

    /// Get a specific card by ID
    fn get_card_by_id(&self, card_id: i32) -> impl Future<Output = Result<Option<Card>, String>> + Send;

    /// Get today's drop for a user (if exists)
    fn get_todays_drop(&self, user_id: UserId) -> impl Future<Output = Result<Option<DailyDrop>, String>> + Send;

    /// Create a new daily drop for a user
    fn create_drop(&self, drop: DailyDrop) -> impl Future<Output = Result<DailyDrop, String>> + Send;

    /// Mark a drop as claimed with the chosen card
    fn claim_drop(&self, drop_id: DropId, card_id: i32) -> impl Future<Output = Result<(), String>> + Send;

    /// Get user's drop history
    fn get_user_drop_history(&self, user_id: UserId, limit: i32) -> impl Future<Output = Result<Vec<DailyDrop>, String>> + Send;

    /// Check if user is premium
    fn is_user_premium(&self, user_id: UserId) -> impl Future<Output = Result<bool, String>> + Send;

    /// Add card to user's inventory
    fn add_card_to_inventory(&self, user_id: UserId, card_id: i32) -> impl Future<Output = Result<(), String>> + Send;
}

#[derive(Clone)]
pub struct PostgresDailyDropStorage {
    pool: PgPool,
}

impl PostgresDailyDropStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DailyDropStorage for PostgresDailyDropStorage {
    async fn get_all_cards(&self) -> Result<Vec<Card>, String> {
        sqlx::query_as::<_, Card>("SELECT * FROM cards ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| format!("Failed to fetch cards: {}", e))
    }

    async fn get_card_by_id(&self, card_id: i32) -> Result<Option<Card>, String> {
        sqlx::query_as::<_, Card>("SELECT * FROM cards WHERE id = $1")
            .bind(card_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("Failed to fetch card: {}", e))
    }

    async fn get_todays_drop(&self, user_id: UserId) -> Result<Option<DailyDrop>, String> {
        let today_start = Utc::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
        let today_start_utc = DateTime::<Utc>::from_naive_utc_and_offset(today_start, Utc);

        sqlx::query_as::<_, DailyDrop>(
            "SELECT * FROM daily_drops WHERE user_id = $1 AND drop_date >= $2 ORDER BY drop_date DESC LIMIT 1"
        )
        .bind(user_id)
        .bind(today_start_utc)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch today's drop: {}", e))
    }

    async fn create_drop(&self, drop: DailyDrop) -> Result<DailyDrop, String> {
        sqlx::query_as::<_, DailyDrop>(
            "INSERT INTO daily_drops (user_id, drop_date, card_ids, chosen_card_id, claimed) 
             VALUES ($1, $2, $3, $4, $5) 
             RETURNING *"
        )
        .bind(drop.user_id)
        .bind(drop.drop_date)
        .bind(&drop.card_ids)
        .bind(drop.chosen_card_id)
        .bind(drop.claimed)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to create drop: {}", e))
    }

    async fn claim_drop(&self, drop_id: DropId, card_id: i32) -> Result<(), String> {
        sqlx::query(
            "UPDATE daily_drops SET chosen_card_id = $1, claimed = true WHERE id = $2"
        )
        .bind(card_id)
        .bind(drop_id)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to claim drop: {}", e))?;

        Ok(())
    }

    async fn get_user_drop_history(&self, user_id: UserId, limit: i32) -> Result<Vec<DailyDrop>, String> {
        sqlx::query_as::<_, DailyDrop>(
            "SELECT * FROM daily_drops WHERE user_id = $1 ORDER BY drop_date DESC LIMIT $2"
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch drop history: {}", e))
    }

    async fn is_user_premium(&self, user_id: UserId) -> Result<bool, String> {
        // Check if user has premium subscription
        // If the table doesn't exist, we assume no premium users
        let result = sqlx::query(
            "SELECT EXISTS(
                SELECT 1 FROM user_subscriptions 
                WHERE user_id = $1 
                AND status = 'active' 
                AND expires_at > NOW()
            ) as is_premium"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            // If table doesn't exist, return false (no premium)
            if e.to_string().contains("does not exist") {
                return "false".to_string();
            }
            format!("Failed to check premium status: {}", e)
        })?;

        if let Some(row) = result {
            let is_premium: bool = row.try_get("is_premium").unwrap_or(false);
            Ok(is_premium)
        } else {
            Ok(false)
        }
    }

    async fn add_card_to_inventory(&self, user_id: UserId, card_id: i32) -> Result<(), String> {
        // Insert or update user_cards table
        sqlx::query(
            "INSERT INTO user_cards (user_id, card_id, quantity, acquired_at) 
             VALUES ($1, $2, 1, NOW()) 
             ON CONFLICT (user_id, card_id) 
             DO UPDATE SET quantity = user_cards.quantity + 1"
        )
        .bind(user_id)
        .bind(card_id)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to add card to inventory: {}", e))?;

        Ok(())
    }
}
