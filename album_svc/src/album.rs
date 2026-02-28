use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::Card;

pub type AlbumId = i64;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Album {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub max_slots: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Album {
    pub fn new(user_id: i64, name: String, description: Option<String>, max_slots: i32) -> Self {
        let now = Utc::now();
        Self {
            id: 0,
            user_id,
            name,
            description,
            max_slots,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AlbumCard {
    pub id: i64,
    pub album_id: i64,
    pub card_id: i32,
    pub slot_position: i32,
    pub added_at: DateTime<Utc>,
}

impl AlbumCard {
    pub fn new(album_id: i64, card_id: i32, slot_position: i32) -> Self {
        Self {
            id: 0,
            album_id,
            card_id,
            slot_position,
            added_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumWithCards {
    pub album: Album,
    pub cards: Vec<(i32, Card)>, // (slot_position, card)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAlbumRequest {
    pub name: String,
    pub description: Option<String>,
    pub max_slots: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddCardToAlbumRequest {
    pub card_id: i32,
    pub slot_position: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AlbumRenderOptions {
    pub width: u32,
    pub height: u32,
    pub cards_per_row: u32,
    pub show_empty_slots: bool,
    pub background_color: Option<String>,
}

impl Default for AlbumRenderOptions {
    fn default() -> Self {
        Self {
            width: 1200,
            height: 800,
            cards_per_row: 4,
            show_empty_slots: true,
            background_color: Some("#2c3e50".to_string()),
        }
    }
}
