use crate::{Album, AlbumCard, AlbumId, AlbumStorage, AlbumWithCards};
use crate::album_storage::UserId;
use chrono::Utc;
use std::sync::Arc;

pub trait AlbumServiceTrait: Send + Sync {
    async fn create_album(&self, user_id: UserId, name: String, description: Option<String>, max_slots: i32) -> Result<Album, String>;
    async fn get_album(&self, album_id: AlbumId) -> Result<AlbumWithCards, String>;
    async fn get_user_albums(&self, user_id: UserId) -> Result<Vec<Album>, String>;
    async fn add_card_to_album(&self, user_id: UserId, album_id: AlbumId, card_id: i32, slot_position: i32) -> Result<AlbumCard, String>;
    async fn remove_card_from_album(&self, user_id: UserId, album_id: AlbumId, slot_position: i32) -> Result<(), String>;
    async fn update_album(&self, user_id: UserId, album_id: AlbumId, name: Option<String>, description: Option<String>, max_slots: Option<i32>) -> Result<Album, String>;
    async fn delete_album(&self, user_id: UserId, album_id: AlbumId) -> Result<(), String>;
}

#[derive(Clone)]
pub struct AlbumService<S: AlbumStorage> {
    storage: Arc<S>,
}

impl<S: AlbumStorage> AlbumService<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }

    async fn verify_album_ownership(&self, user_id: UserId, album_id: AlbumId) -> Result<Album, String> {
        let album = self.storage.get_album_by_id(album_id).await?
            .ok_or_else(|| "Album not found".to_string())?;

        if album.user_id != user_id {
            return Err("You don't own this album".to_string());
        }

        Ok(album)
    }
}

impl<S: AlbumStorage + 'static> AlbumServiceTrait for AlbumService<S> {
    async fn create_album(
        &self,
        user_id: UserId,
        name: String,
        description: Option<String>,
        max_slots: i32,
    ) -> Result<Album, String> {
        if name.trim().is_empty() {
            return Err("Album name cannot be empty".to_string());
        }

        if max_slots < 1 || max_slots > 100 {
            return Err("Album must have between 1 and 100 slots".to_string());
        }

        let album = Album::new(user_id, name, description, max_slots);
        self.storage.create_album(album).await
    }

    async fn get_album(&self, album_id: AlbumId) -> Result<AlbumWithCards, String> {
        self.storage.get_album_with_cards(album_id).await?
            .ok_or_else(|| "Album not found".to_string())
    }

    async fn get_user_albums(&self, user_id: UserId) -> Result<Vec<Album>, String> {
        self.storage.get_user_albums(user_id).await
    }

    async fn add_card_to_album(
        &self,
        user_id: UserId,
        album_id: AlbumId,
        card_id: i32,
        slot_position: i32,
    ) -> Result<AlbumCard, String> {
        // Verify album ownership
        let album = self.verify_album_ownership(user_id, album_id).await?;

        // Verify slot position is valid
        if slot_position < 0 || slot_position >= album.max_slots {
            return Err(format!("Invalid slot position. Must be between 0 and {}", album.max_slots - 1));
        }

        // Verify user owns the card
        if !self.storage.user_owns_card(user_id, card_id).await? {
            return Err("You don't own this card".to_string());
        }

        // Check if slot is already occupied
        let album_with_cards = self.storage.get_album_with_cards(album_id).await?
            .ok_or_else(|| "Album not found".to_string())?;

        if album_with_cards.cards.iter().any(|(pos, _)| *pos == slot_position) {
            return Err("Slot is already occupied. Remove the card first or choose another slot.".to_string());
        }

        let album_card = AlbumCard::new(album_id, card_id, slot_position);
        self.storage.add_card_to_album(album_card).await
    }

    async fn remove_card_from_album(
        &self,
        user_id: UserId,
        album_id: AlbumId,
        slot_position: i32,
    ) -> Result<(), String> {
        // Verify album ownership
        self.verify_album_ownership(user_id, album_id).await?;

        self.storage.remove_card_from_album(album_id, slot_position).await
    }

    async fn update_album(
        &self,
        user_id: UserId,
        album_id: AlbumId,
        name: Option<String>,
        description: Option<String>,
        max_slots: Option<i32>,
    ) -> Result<Album, String> {
        // Verify album ownership
        let mut album = self.verify_album_ownership(user_id, album_id).await?;

        // Update fields if provided
        if let Some(new_name) = name {
            if new_name.trim().is_empty() {
                return Err("Album name cannot be empty".to_string());
            }
            album.name = new_name;
        }

        if let Some(new_desc) = description {
            album.description = Some(new_desc);
        }

        if let Some(new_max_slots) = max_slots {
            if new_max_slots < 1 || new_max_slots > 100 {
                return Err("Album must have between 1 and 100 slots".to_string());
            }

            // Check if reducing slots would remove existing cards
            let album_with_cards = self.storage.get_album_with_cards(album_id).await?
                .ok_or_else(|| "Album not found".to_string())?;

            let max_used_slot = album_with_cards.cards.iter()
                .map(|(pos, _)| *pos)
                .max()
                .unwrap_or(-1);

            if new_max_slots <= max_used_slot {
                return Err(format!("Cannot reduce slots to {}. Highest occupied slot is {}", new_max_slots, max_used_slot));
            }

            album.max_slots = new_max_slots;
        }

        album.updated_at = Utc::now();
        self.storage.update_album(album).await
    }

    async fn delete_album(&self, user_id: UserId, album_id: AlbumId) -> Result<(), String> {
        // Verify album ownership
        self.verify_album_ownership(user_id, album_id).await?;

        self.storage.delete_album(album_id).await
    }
}
