use crate::{Card, CardCondition, DustStorage};
use common::{NamedEntity, Storage};
use serde::{Deserialize, Serialize};

pub type UserId = i64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeResult {
    pub card_id: u32,
    pub card_name: String,
    pub previous_condition: String,
    pub new_condition: String,
    pub dust_spent: u32,
    pub remaining_dust: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradePreview {
    pub card_id: u32,
    pub card_name: String,
    pub current_condition: String,
    pub next_condition: Option<String>,
    pub upgrade_cost: Option<u32>,
    pub can_afford: bool,
    pub user_dust: i64,
}

#[derive(Clone)]
pub struct UpgradeService<S: Storage<Card>> {
    card_storage: S,
    dust_storage: DustStorage,
}

impl<S: Storage<Card>> UpgradeService<S> {
    pub fn new(card_storage: S, dust_storage: DustStorage) -> Self {
        Self {
            card_storage,
            dust_storage,
        }
    }

    /// Upgrade a card instance's condition using dust
    /// Note: current_condition parameter should come from the CardInstance
    /// The caller is responsible for updating the CardInstance with the new condition
    pub async fn upgrade_card(&self, user_id: UserId, card_id: u32, current_condition: CardCondition) -> Result<UpgradeResult, String> {
        // Retrieve the card for name information
        let card = self.card_storage.find_one(card_id).await?
            .ok_or_else(|| format!("Card {} not found", card_id))?;

        let previous_condition_str = current_condition.as_str().to_string();

        // Check if upgrade is possible
        let next_condition = current_condition.next_condition()
            .ok_or_else(|| "Card is already at maximum condition (Mint)".to_string())?;

        let upgrade_cost = current_condition.upgrade_cost()
            .ok_or_else(|| "Card is already at maximum condition".to_string())?;

        // Check if user has enough dust
        let user_dust = self.dust_storage.get_dust(user_id).await?;
        if user_dust < upgrade_cost as i64 {
            return Err(format!(
                "Insufficient dust. Have: {}, Need: {}",
                user_dust, upgrade_cost
            ));
        }

        // Deduct dust
        let remaining_dust = self.dust_storage.subtract_dust(user_id, upgrade_cost as i64).await?;

        Ok(UpgradeResult {
            card_id,
            card_name: card.name().clone(),
            previous_condition: previous_condition_str,
            new_condition: next_condition.as_str().to_string(),
            dust_spent: upgrade_cost,
            remaining_dust,
        })
    }

    /// Preview the cost and outcome of upgrading a card instance
    /// Note: current_condition parameter should come from the CardInstance
    pub async fn preview_upgrade(&self, user_id: UserId, card_id: u32, current_condition: CardCondition) -> Result<UpgradePreview, String> {
        let card = self.card_storage.find_one(card_id).await?
            .ok_or_else(|| format!("Card {} not found", card_id))?;

        let next_condition = current_condition.next_condition();
        let upgrade_cost = current_condition.upgrade_cost();

        let user_dust = self.dust_storage.get_dust(user_id).await?;
        let can_afford = match upgrade_cost {
            Some(cost) => user_dust >= cost as i64,
            None => false,
        };

        Ok(UpgradePreview {
            card_id,
            card_name: card.name().clone(),
            current_condition: current_condition.as_str().to_string(),
            next_condition: next_condition.map(|c| c.as_str().to_string()),
            upgrade_cost,
            can_afford,
            user_dust,
        })
    }

    /// Get upgrade costs for all condition levels
    pub fn get_upgrade_costs() -> Vec<(String, String, Option<u32>)> {
        CardCondition::all()
            .iter()
            .map(|condition| {
                let current = condition.as_str().to_string();
                let next = condition.next_condition().map(|c| c.as_str().to_string())
                    .unwrap_or_else(|| "MAX".to_string());
                let cost = condition.upgrade_cost();
                (current, next, cost)
            })
            .collect()
    }
}
