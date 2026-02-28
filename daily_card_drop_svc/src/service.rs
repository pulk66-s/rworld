use crate::{Card, DailyDrop, DailyDropResponse, DailyDropStorage, UserId};
use rand::seq::SliceRandom;
use std::sync::Arc;

pub trait DailyDropServiceTrait: Send + Sync {
    /// Get or create today's drop for a user
    async fn get_todays_drop(&self, user_id: UserId) -> Result<DailyDropResponse, String>;

    /// Claim a card from today's drop
    async fn claim_card(&self, user_id: UserId, card_id: i32) -> Result<Card, String>;

    /// Get user's drop history
    async fn get_drop_history(&self, user_id: UserId) -> Result<Vec<DailyDrop>, String>;

    /// Admin: Add a new card to the pool
    async fn add_card(&self, card: Card) -> Result<Card, String>;
}

#[derive(Clone)]
pub struct DailyDropService<S: DailyDropStorage> {
    storage: Arc<S>,
}

impl<S: DailyDropStorage> DailyDropService<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }

    /// Generate random cards based on rarity weights
    fn generate_random_cards(&self, all_cards: &[Card], count: usize) -> Vec<Card> {
        let mut rng = rand::thread_rng();
        let mut weighted_cards = Vec::new();

        // Build weighted list
        for card in all_cards {
            if let Ok(rarity) = card.rarity() {
                let weight = rarity.drop_weight();
                for _ in 0..weight {
                    weighted_cards.push(card.clone());
                }
            }
        }

        // Shuffle and pick
        weighted_cards.shuffle(&mut rng);
        weighted_cards.into_iter().take(count).collect()
    }
}

impl<S: DailyDropStorage + 'static> DailyDropServiceTrait for DailyDropService<S> {
    async fn get_todays_drop(&self, user_id: UserId) -> Result<DailyDropResponse, String> {
        // Check if user already has a drop today
        if let Some(existing_drop) = self.storage.get_todays_drop(user_id).await? {
            // Fetch the cards for this drop
            let mut cards = Vec::new();
            for card_id in &existing_drop.card_ids {
                if let Some(card) = self.storage.get_card_by_id(*card_id).await? {
                    cards.push(card);
                }
            }

            return Ok(DailyDropResponse {
                drop_id: existing_drop.id,
                cards,
                drop_date: existing_drop.drop_date,
                already_claimed: existing_drop.claimed,
            });
        }

        // Generate new drop
        let is_premium = self.storage.is_user_premium(user_id).await?;
        let card_count = if is_premium { 4 } else { 3 };

        // Get all available cards
        let all_cards = self.storage.get_all_cards().await?;
        if all_cards.is_empty() {
            return Err("No cards available in the pool".to_string());
        }

        // Generate random cards
        let selected_cards = self.generate_random_cards(&all_cards, card_count);
        if selected_cards.len() < card_count {
            return Err("Not enough cards to generate drop".to_string());
        }

        let card_ids: Vec<i32> = selected_cards.iter().map(|c| c.card_id()).collect();

        // Create the drop
        let drop = DailyDrop::new(user_id, card_ids);
        let created_drop = self.storage.create_drop(drop).await?;

        Ok(DailyDropResponse {
            drop_id: created_drop.id,
            cards: selected_cards,
            drop_date: created_drop.drop_date,
            already_claimed: false,
        })
    }

    async fn claim_card(&self, user_id: UserId, card_id: i32) -> Result<Card, String> {
        // Get today's drop
        let drop = self.storage.get_todays_drop(user_id).await?
            .ok_or("No drop available for today")?;

        // Verify the drop hasn't been claimed
        if drop.claimed {
            return Err("Drop already claimed today".to_string());
        }

        // Verify the card is in the drop
        if !drop.card_ids.contains(&card_id) {
            return Err("Card is not in today's drop options".to_string());
        }

        // Get the card details
        let card = self.storage.get_card_by_id(card_id).await?
            .ok_or("Card not found")?;

        // Mark drop as claimed
        self.storage.claim_drop(drop.id, card_id).await?;

        // Add card to user's inventory
        self.storage.add_card_to_inventory(user_id, card_id).await?;

        Ok(card)
    }

    async fn get_drop_history(&self, user_id: UserId) -> Result<Vec<DailyDrop>, String> {
        self.storage.get_user_drop_history(user_id, 30).await
    }

    async fn add_card(&self, _card: Card) -> Result<Card, String> {
        // This would require a storage method to insert cards
        // For now, return an error as this is an admin function
        Err("Not implemented - use database directly to add cards".to_string())
    }
}
