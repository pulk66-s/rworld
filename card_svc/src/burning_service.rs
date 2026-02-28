use crate::{Card, CardRarity, DustStorage};
use common::{NamedEntity, Storage};
use serde::{Deserialize, Serialize};

pub type UserId = i64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BurnResult {
    pub card_name: String,
    pub card_rarity: String,
    pub card_condition: String,
    pub dust_earned: u32,
    pub total_dust: i64,
}

#[derive(Clone)]
pub struct BurningService<S: Storage<Card>> {
    card_storage: S,
    dust_storage: DustStorage,
}

impl<S: Storage<Card>> BurningService<S> {
    pub fn new(card_storage: S, dust_storage: DustStorage) -> Self {
        Self {
            card_storage,
            dust_storage,
        }
    }

    /// Burn a single card and award dust to the user
    pub async fn burn_card(&self, user_id: UserId, card_id: u32) -> Result<BurnResult, String> {
        // Retrieve the card
        let card = self.card_storage.find_one(card_id).await?
            .ok_or_else(|| format!("Card {} not found", card_id))?;

        // Calculate dust based on condition and rarity
        let dust_earned = self.calculate_dust_value(&card)?;

        // Delete the card
        self.card_storage.delete(card_id).await?;

        // Add dust to user
        let total_dust = self.dust_storage.add_dust(user_id, dust_earned as i64).await?;

        Ok(BurnResult {
            card_name: card.name().clone(),
            card_rarity: card.rarity_str().to_string(),
            card_condition: card.condition_str().to_string(),
            dust_earned,
            total_dust,
        })
    }

    /// Burn multiple cards at once
    pub async fn burn_cards(&self, user_id: UserId, card_ids: Vec<u32>) -> Result<Vec<BurnResult>, String> {
        let mut results = Vec::new();

        for card_id in card_ids {
            let result = self.burn_card(user_id, card_id).await?;
            results.push(result);
        }

        Ok(results)
    }

    /// Calculate dust value for a card based on condition and rarity
    fn calculate_dust_value(&self, card: &Card) -> Result<u32, String> {
        let condition = card.condition()?;
        let rarity = card.rarity()?;

        let base_dust = condition.dust_value();
        let rarity_multiplier = self.rarity_multiplier(&rarity);

        Ok(base_dust * rarity_multiplier)
    }

    /// Get the rarity multiplier for dust calculation
    fn rarity_multiplier(&self, rarity: &CardRarity) -> u32 {
        match rarity {
            CardRarity::Common => 1,
            CardRarity::Uncommon => 2,
            CardRarity::Rare => 4,
            CardRarity::Epic => 8,
            CardRarity::Legendary => 15,
        }
    }

    /// Preview how much dust a card would give without burning it
    pub async fn preview_burn(&self, card_id: u32) -> Result<u32, String> {
        let card = self.card_storage.find_one(card_id).await?
            .ok_or_else(|| format!("Card {} not found", card_id))?;

        self.calculate_dust_value(&card)
    }
}
