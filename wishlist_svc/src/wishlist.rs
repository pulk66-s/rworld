use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type UserId = i64;
pub type WishlistItemId = i64;
pub type CardId = i64;

/// Priority level for wishlist items
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
pub enum WishlistPriority {
    Low,
    Medium,
    High,
}

impl std::fmt::Display for WishlistPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WishlistPriority::Low => write!(f, "low"),
            WishlistPriority::Medium => write!(f, "medium"),
            WishlistPriority::High => write!(f, "high"),
        }
    }
}

impl Default for WishlistPriority {
    fn default() -> Self {
        WishlistPriority::Medium
    }
}

/// Represents a card on a user's wishlist
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WishlistItem {
    pub id: WishlistItemId,
    pub user_id: UserId,
    pub card_id: CardId,
    pub priority: WishlistPriority,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WishlistItem {
    /// Create a new wishlist item
    pub fn new(
        user_id: UserId,
        card_id: CardId,
        priority: Option<WishlistPriority>,
        notes: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: 0,
            user_id,
            card_id,
            priority: priority.unwrap_or_default(),
            notes,
            created_at: now,
            updated_at: now,
        }
    }

    /// Update priority
    pub fn set_priority(&mut self, priority: WishlistPriority) {
        self.priority = priority;
        self.updated_at = Utc::now();
    }

    /// Update notes
    pub fn set_notes(&mut self, notes: Option<String>) {
        self.notes = notes;
        self.updated_at = Utc::now();
    }
}

/// Wishlist item with card details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishlistItemWithCard {
    pub id: WishlistItemId,
    pub user_id: UserId,
    pub card_id: CardId,
    pub card_name: String,
    pub card_rarity: Option<String>,
    pub priority: WishlistPriority,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Statistics about a user's wishlist
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishlistStats {
    pub total_items: i64,
    pub high_priority: i64,
    pub medium_priority: i64,
    pub low_priority: i64,
}

impl Default for WishlistStats {
    fn default() -> Self {
        Self {
            total_items: 0,
            high_priority: 0,
            medium_priority: 0,
            low_priority: 0,
        }
    }
}
