use crate::{CardId, UserId, WishlistItem, WishlistItemId, WishlistItemWithCard, WishlistPriority, WishlistStats};
use sqlx::{PgPool, Row};
use std::future::Future;

pub trait WishlistStorage: Send + Sync + Clone {
    /// Add a card to user's wishlist
    fn add_item(&self, item: &WishlistItem) -> impl Future<Output = Result<WishlistItem, String>> + Send;

    /// Get a specific wishlist item
    fn get_item(&self, item_id: WishlistItemId, user_id: UserId) -> impl Future<Output = Result<Option<WishlistItem>, String>> + Send;

    /// Get all wishlist items for a user
    fn get_user_wishlist(&self, user_id: UserId) -> impl Future<Output = Result<Vec<WishlistItemWithCard>, String>> + Send;

    /// Get wishlist items by priority
    fn get_by_priority(&self, user_id: UserId, priority: WishlistPriority) -> impl Future<Output = Result<Vec<WishlistItemWithCard>, String>> + Send;

    /// Update wishlist item
    fn update_item(&self, item: &WishlistItem) -> impl Future<Output = Result<WishlistItem, String>> + Send;

    /// Remove item from wishlist
    fn remove_item(&self, item_id: WishlistItemId, user_id: UserId) -> impl Future<Output = Result<(), String>> + Send;

    /// Check if card is already on wishlist
    fn is_on_wishlist(&self, user_id: UserId, card_id: CardId) -> impl Future<Output = Result<bool, String>> + Send;

    /// Get wishlist statistics
    fn get_stats(&self, user_id: UserId) -> impl Future<Output = Result<WishlistStats, String>> + Send;

    /// Search wishlist by card name
    fn search_wishlist(&self, user_id: UserId, query: &str) -> impl Future<Output = Result<Vec<WishlistItemWithCard>, String>> + Send;
}

#[derive(Clone)]
pub struct PostgresWishlistStorage {
    pool: PgPool,
}

impl PostgresWishlistStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl WishlistStorage for PostgresWishlistStorage {
    async fn add_item(&self, item: &WishlistItem) -> Result<WishlistItem, String> {
        let result = sqlx::query_as::<_, WishlistItem>(
            r#"
            INSERT INTO wishlist_items (user_id, card_id, priority, notes, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(item.user_id)
        .bind(item.card_id)
        .bind(&item.priority)
        .bind(&item.notes)
        .bind(item.created_at)
        .bind(item.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to add wishlist item: {}", e))?;

        Ok(result)
    }

    async fn get_item(&self, item_id: WishlistItemId, user_id: UserId) -> Result<Option<WishlistItem>, String> {
        let result = sqlx::query_as::<_, WishlistItem>(
            r#"
            SELECT * FROM wishlist_items
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(item_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to get wishlist item: {}", e))?;

        Ok(result)
    }

    async fn get_user_wishlist(&self, user_id: UserId) -> Result<Vec<WishlistItemWithCard>, String> {
        let rows = sqlx::query(
            r#"
            SELECT 
                w.id, w.user_id, w.card_id, w.priority, w.notes, 
                w.created_at, w.updated_at,
                c.name as card_name, c.rarity as card_rarity
            FROM wishlist_items w
            JOIN cards c ON w.card_id = c.id
            WHERE w.user_id = $1
            ORDER BY 
                CASE w.priority
                    WHEN 'high' THEN 1
                    WHEN 'medium' THEN 2
                    WHEN 'low' THEN 3
                END,
                w.created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get user wishlist: {}", e))?;

        let items = rows
            .into_iter()
            .map(|row| WishlistItemWithCard {
                id: row.get("id"),
                user_id: row.get("user_id"),
                card_id: row.get("card_id"),
                card_name: row.get("card_name"),
                card_rarity: row.get("card_rarity"),
                priority: row.get("priority"),
                notes: row.get("notes"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            })
            .collect();

        Ok(items)
    }

    async fn get_by_priority(&self, user_id: UserId, priority: WishlistPriority) -> Result<Vec<WishlistItemWithCard>, String> {
        let rows = sqlx::query(
            r#"
            SELECT 
                w.id, w.user_id, w.card_id, w.priority, w.notes, 
                w.created_at, w.updated_at,
                c.name as card_name, c.rarity as card_rarity
            FROM wishlist_items w
            JOIN cards c ON w.card_id = c.id
            WHERE w.user_id = $1 AND w.priority = $2
            ORDER BY w.created_at DESC
            "#,
        )
        .bind(user_id)
        .bind(&priority)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get wishlist by priority: {}", e))?;

        let items = rows
            .into_iter()
            .map(|row| WishlistItemWithCard {
                id: row.get("id"),
                user_id: row.get("user_id"),
                card_id: row.get("card_id"),
                card_name: row.get("card_name"),
                card_rarity: row.get("card_rarity"),
                priority: row.get("priority"),
                notes: row.get("notes"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            })
            .collect();

        Ok(items)
    }

    async fn update_item(&self, item: &WishlistItem) -> Result<WishlistItem, String> {
        let result = sqlx::query_as::<_, WishlistItem>(
            r#"
            UPDATE wishlist_items
            SET priority = $2, notes = $3, updated_at = $4
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(item.id)
        .bind(&item.priority)
        .bind(&item.notes)
        .bind(item.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to update wishlist item: {}", e))?;

        Ok(result)
    }

    async fn remove_item(&self, item_id: WishlistItemId, user_id: UserId) -> Result<(), String> {
        let result = sqlx::query(
            r#"
            DELETE FROM wishlist_items
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(item_id)
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to remove wishlist item: {}", e))?;

        if result.rows_affected() == 0 {
            return Err("Wishlist item not found".to_string());
        }

        Ok(())
    }

    async fn is_on_wishlist(&self, user_id: UserId, card_id: CardId) -> Result<bool, String> {
        let result = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM wishlist_items
            WHERE user_id = $1 AND card_id = $2
            "#,
        )
        .bind(user_id)
        .bind(card_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to check wishlist: {}", e))?;

        Ok(result > 0)
    }

    async fn get_stats(&self, user_id: UserId) -> Result<WishlistStats, String> {
        let row = sqlx::query(
            r#"
            SELECT 
                COUNT(*) as total,
                COUNT(*) FILTER (WHERE priority = 'high') as high_priority,
                COUNT(*) FILTER (WHERE priority = 'medium') as medium_priority,
                COUNT(*) FILTER (WHERE priority = 'low') as low_priority
            FROM wishlist_items
            WHERE user_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to get wishlist stats: {}", e))?;

        Ok(WishlistStats {
            total_items: row.get("total"),
            high_priority: row.get("high_priority"),
            medium_priority: row.get("medium_priority"),
            low_priority: row.get("low_priority"),
        })
    }

    async fn search_wishlist(&self, user_id: UserId, query: &str) -> Result<Vec<WishlistItemWithCard>, String> {
        let search_pattern = format!("%{}%", query);
        
        let rows = sqlx::query(
            r#"
            SELECT 
                w.id, w.user_id, w.card_id, w.priority, w.notes, 
                w.created_at, w.updated_at,
                c.name as card_name, c.rarity as card_rarity
            FROM wishlist_items w
            JOIN cards c ON w.card_id = c.id
            WHERE w.user_id = $1 AND c.name ILIKE $2
            ORDER BY 
                CASE w.priority
                    WHEN 'high' THEN 1
                    WHEN 'medium' THEN 2
                    WHEN 'low' THEN 3
                END,
                w.created_at DESC
            "#,
        )
        .bind(user_id)
        .bind(&search_pattern)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to search wishlist: {}", e))?;

        let items = rows
            .into_iter()
            .map(|row| WishlistItemWithCard {
                id: row.get("id"),
                user_id: row.get("user_id"),
                card_id: row.get("card_id"),
                card_name: row.get("card_name"),
                card_rarity: row.get("card_rarity"),
                priority: row.get("priority"),
                notes: row.get("notes"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            })
            .collect();

        Ok(items)
    }
}
