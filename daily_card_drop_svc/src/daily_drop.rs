use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type UserId = i64;
pub type DropId = i64;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DailyDrop {
    pub id: i64,
    pub user_id: i64,
    pub drop_date: DateTime<Utc>,
    pub card_ids: Vec<i32>,
    pub chosen_card_id: Option<i32>,
    pub claimed: bool,
}

impl DailyDrop {
    pub fn new(user_id: UserId, card_ids: Vec<i32>) -> Self {
        Self {
            id: 0,
            user_id,
            drop_date: Utc::now(),
            card_ids,
            chosen_card_id: None,
            claimed: false,
        }
    }

    pub fn is_available(&self) -> bool {
        !self.claimed && self.chosen_card_id.is_none()
    }

    pub fn claim(&mut self, card_id: i32) -> Result<(), String> {
        if !self.card_ids.contains(&card_id) {
            return Err("Card not in drop options".to_string());
        }
        if self.claimed {
            return Err("Drop already claimed".to_string());
        }
        self.chosen_card_id = Some(card_id);
        self.claimed = true;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyDropResponse {
    pub drop_id: i64,
    pub cards: Vec<crate::Card>,
    pub drop_date: DateTime<Utc>,
    pub already_claimed: bool,
}
