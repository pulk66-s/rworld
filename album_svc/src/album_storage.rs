use crate::{Album, AlbumCard, AlbumId, AlbumWithCards, Card};
use sqlx::PgPool;
use std::future::Future;

pub type UserId = i64;

pub trait AlbumStorage: Send + Sync {
    /// Create a new album
    fn create_album(&self, album: Album) -> impl Future<Output = Result<Album, String>> + Send;

    /// Get an album by ID
    fn get_album_by_id(&self, album_id: AlbumId) -> impl Future<Output = Result<Option<Album>, String>> + Send;

    /// Get all albums for a user
    fn get_user_albums(&self, user_id: UserId) -> impl Future<Output = Result<Vec<Album>, String>> + Send;

    /// Get album with all its cards
    fn get_album_with_cards(&self, album_id: AlbumId) -> impl Future<Output = Result<Option<AlbumWithCards>, String>> + Send;

    /// Add a card to an album at a specific position
    fn add_card_to_album(&self, album_card: AlbumCard) -> impl Future<Output = Result<AlbumCard, String>> + Send;

    /// Remove a card from an album
    fn remove_card_from_album(&self, album_id: AlbumId, slot_position: i32) -> impl Future<Output = Result<(), String>> + Send;

    /// Check if user owns a card
    fn user_owns_card(&self, user_id: UserId, card_id: i32) -> impl Future<Output = Result<bool, String>> + Send;

    /// Update album details
    fn update_album(&self, album: Album) -> impl Future<Output = Result<Album, String>> + Send;

    /// Delete an album
    fn delete_album(&self, album_id: AlbumId) -> impl Future<Output = Result<(), String>> + Send;
}

#[derive(Clone)]
pub struct PostgresAlbumStorage {
    pool: PgPool,
}

impl PostgresAlbumStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl AlbumStorage for PostgresAlbumStorage {
    async fn create_album(&self, album: Album) -> Result<Album, String> {
        sqlx::query_as::<_, Album>(
            "INSERT INTO albums (user_id, name, description, max_slots, created_at, updated_at) 
             VALUES ($1, $2, $3, $4, $5, $6) 
             RETURNING *"
        )
        .bind(album.user_id)
        .bind(&album.name)
        .bind(&album.description)
        .bind(album.max_slots)
        .bind(album.created_at)
        .bind(album.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to create album: {}", e))
    }

    async fn get_album_by_id(&self, album_id: AlbumId) -> Result<Option<Album>, String> {
        sqlx::query_as::<_, Album>("SELECT * FROM albums WHERE id = $1")
            .bind(album_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("Failed to fetch album: {}", e))
    }

    async fn get_user_albums(&self, user_id: UserId) -> Result<Vec<Album>, String> {
        sqlx::query_as::<_, Album>(
            "SELECT * FROM albums WHERE user_id = $1 ORDER BY created_at DESC"
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch user albums: {}", e))
    }

    async fn get_album_with_cards(&self, album_id: AlbumId) -> Result<Option<AlbumWithCards>, String> {
        // Get the album
        let album = match self.get_album_by_id(album_id).await? {
            Some(a) => a,
            None => return Ok(None),
        };

        // Get all cards in the album with their positions
        let cards = sqlx::query_as::<_, (i32, i32, String, String, String, String, Option<String>)>(
            "SELECT ac.slot_position, c.id, c.name, c.description, c.rarity, c.condition, c.image_url
             FROM album_cards ac
             INNER JOIN cards c ON ac.card_id = c.id
             WHERE ac.album_id = $1
             ORDER BY ac.slot_position"
        )
        .bind(album_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch album cards: {}", e))?;

        let cards_vec = cards
            .into_iter()
            .map(|(slot_pos, id, name, desc, rarity, condition, img)| {
                (
                    slot_pos,
                    Card::with_id(id, name, desc, rarity, condition, img),
                )
            })
            .collect();

        Ok(Some(AlbumWithCards {
            album,
            cards: cards_vec,
        }))
    }

    async fn add_card_to_album(&self, album_card: AlbumCard) -> Result<AlbumCard, String> {
        sqlx::query_as::<_, AlbumCard>(
            "INSERT INTO album_cards (album_id, card_id, slot_position, added_at) 
             VALUES ($1, $2, $3, $4) 
             RETURNING *"
        )
        .bind(album_card.album_id)
        .bind(album_card.card_id)
        .bind(album_card.slot_position)
        .bind(album_card.added_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to add card to album: {}", e))
    }

    async fn remove_card_from_album(&self, album_id: AlbumId, slot_position: i32) -> Result<(), String> {
        sqlx::query(
            "DELETE FROM album_cards WHERE album_id = $1 AND slot_position = $2"
        )
        .bind(album_id)
        .bind(slot_position)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to remove card from album: {}", e))?;

        Ok(())
    }

    async fn user_owns_card(&self, user_id: UserId, card_id: i32) -> Result<bool, String> {
        let result = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM user_cards WHERE user_id = $1 AND card_id = $2 AND quantity > 0)"
        )
        .bind(user_id)
        .bind(card_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to check card ownership: {}", e))?;

        Ok(result)
    }

    async fn update_album(&self, album: Album) -> Result<Album, String> {
        sqlx::query_as::<_, Album>(
            "UPDATE albums SET name = $1, description = $2, max_slots = $3, updated_at = $4 
             WHERE id = $5 
             RETURNING *"
        )
        .bind(&album.name)
        .bind(&album.description)
        .bind(album.max_slots)
        .bind(album.updated_at)
        .bind(album.id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to update album: {}", e))
    }

    async fn delete_album(&self, album_id: AlbumId) -> Result<(), String> {
        sqlx::query("DELETE FROM albums WHERE id = $1")
            .bind(album_id)
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to delete album: {}", e))?;

        Ok(())
    }
}
