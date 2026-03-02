use crate::{CardId, UserId, WishlistItem, WishlistItemId, WishlistItemWithCard, WishlistPriority, WishlistStats, WishlistStorage};
use std::future::Future;
use std::sync::Arc;

pub trait WishlistServiceTrait: Send + Sync {
    /// Add a card to user's wishlist
    fn add_to_wishlist(
        &self,
        user_id: UserId,
        card_id: CardId,
        priority: Option<WishlistPriority>,
        notes: Option<String>,
    ) -> impl Future<Output = Result<WishlistItem, String>> + Send;

    /// Get user's complete wishlist
    fn get_wishlist(&self, user_id: UserId) -> impl Future<Output = Result<Vec<WishlistItemWithCard>, String>> + Send;

    /// Get wishlist items by priority
    fn get_by_priority(
        &self,
        user_id: UserId,
        priority: WishlistPriority,
    ) -> impl Future<Output = Result<Vec<WishlistItemWithCard>, String>> + Send;

    /// Update wishlist item priority and notes
    fn update_item(
        &self,
        item_id: WishlistItemId,
        user_id: UserId,
        priority: Option<WishlistPriority>,
        notes: Option<String>,
    ) -> impl Future<Output = Result<WishlistItem, String>> + Send;

    /// Remove card from wishlist
    fn remove_from_wishlist(&self, item_id: WishlistItemId, user_id: UserId) -> impl Future<Output = Result<(), String>> + Send;

    /// Check if card is on user's wishlist
    fn is_on_wishlist(&self, user_id: UserId, card_id: CardId) -> impl Future<Output = Result<bool, String>> + Send;

    /// Get wishlist statistics
    fn get_stats(&self, user_id: UserId) -> impl Future<Output = Result<WishlistStats, String>> + Send;

    /// Search wishlist by card name
    fn search_wishlist(&self, user_id: UserId, query: &str) -> impl Future<Output = Result<Vec<WishlistItemWithCard>, String>> + Send;
}

#[derive(Clone)]
pub struct WishlistService<S: WishlistStorage> {
    storage: Arc<S>,
}

impl<S: WishlistStorage> WishlistService<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }
}

impl<S: WishlistStorage + 'static> WishlistServiceTrait for WishlistService<S> {
    async fn add_to_wishlist(
        &self,
        user_id: UserId,
        card_id: CardId,
        priority: Option<WishlistPriority>,
        notes: Option<String>,
    ) -> Result<WishlistItem, String> {
        // Check if already on wishlist
        if self.storage.is_on_wishlist(user_id, card_id).await? {
            return Err("Card is already on wishlist".to_string());
        }

        // TODO: Verify card exists

        let item = WishlistItem::new(user_id, card_id, priority, notes);
        self.storage.add_item(&item).await
    }

    async fn get_wishlist(&self, user_id: UserId) -> Result<Vec<WishlistItemWithCard>, String> {
        self.storage.get_user_wishlist(user_id).await
    }

    async fn get_by_priority(
        &self,
        user_id: UserId,
        priority: WishlistPriority,
    ) -> Result<Vec<WishlistItemWithCard>, String> {
        self.storage.get_by_priority(user_id, priority).await
    }

    async fn update_item(
        &self,
        item_id: WishlistItemId,
        user_id: UserId,
        priority: Option<WishlistPriority>,
        notes: Option<String>,
    ) -> Result<WishlistItem, String> {
        let mut item = self
            .storage
            .get_item(item_id, user_id)
            .await?
            .ok_or_else(|| "Wishlist item not found".to_string())?;

        if let Some(p) = priority {
            item.set_priority(p);
        }

        if notes.is_some() {
            item.set_notes(notes);
        }

        self.storage.update_item(&item).await
    }

    async fn remove_from_wishlist(&self, item_id: WishlistItemId, user_id: UserId) -> Result<(), String> {
        self.storage.remove_item(item_id, user_id).await
    }

    async fn is_on_wishlist(&self, user_id: UserId, card_id: CardId) -> Result<bool, String> {
        self.storage.is_on_wishlist(user_id, card_id).await
    }

    async fn get_stats(&self, user_id: UserId) -> Result<WishlistStats, String> {
        self.storage.get_stats(user_id).await
    }

    async fn search_wishlist(&self, user_id: UserId, query: &str) -> Result<Vec<WishlistItemWithCard>, String> {
        if query.trim().is_empty() {
            return Err("Search query cannot be empty".to_string());
        }

        self.storage.search_wishlist(user_id, query).await
    }
}
