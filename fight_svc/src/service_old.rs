use crate::{
    ActionType, CardInstanceId, Fight, FightId, FightRound, FightStats, FightStatus,
    FightStorage, FightSummary, FightWithRounds, UserId,
};
use std::future::Future;
use std::sync::Arc;

pub trait FightServiceTrait: Send + Sync {
    /// Create a new fight challenge
    fn create_fight(
        &self,
        player1_id: UserId,
        player2_id: UserId,
        player1_card_instance_id: CardInstanceId,
        player2_card_instance_id: CardInstanceId,
    ) -> impl Future<Output = Result<Fight, String>> + Send;

    /// Start a pending fight
    fn start_fight(&self, fight_id: FightId, user_id: UserId) -> impl Future<Output = Result<Fight, String>> + Send;

    /// Get fight details
    fn get_fight(&self, fight_id: FightId) -> impl Future<Output = Result<Option<Fight>, String>> + Send;

    /// Get fight with all rounds/history
    fn get_fight_with_rounds(
        &self,
        fight_id: FightId,
    ) -> impl Future<Output = Result<Option<FightWithRounds>, String>> + Send;

    /// Perform an action in a fight
    fn perform_action(
        &self,
        fight_id: FightId,
        user_id: UserId,
        action_type: ActionType,
    ) -> impl Future<Output = Result<FightRound, String>> + Send;

    /// Forfeit a fight
    fn forfeit_fight(&self, fight_id: FightId, user_id: UserId) -> impl Future<Output = Result<Fight, String>> + Send;

    /// Get fights for a user
    fn get_user_fights(
        &self,
        user_id: UserId,
        limit: i64,
    ) -> impl Future<Output = Result<Vec<FightSummary>, String>> + Send;

    /// Get all active fights
    fn get_active_fights(&self, limit: i64) -> impl Future<Output = Result<Vec<FightSummary>, String>> + Send;

    /// Get fight statistics for a user
    fn get_user_stats(&self, user_id: UserId) -> impl Future<Output = Result<FightStats, String>> + Send;
}

#[derive(Clone)]
pub struct FightService<S: FightStorage> {
    storage: Arc<S>,
}

impl<S: FightStorage> FightService<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }

    /// Calculate damage based on action type with some randomness
    fn calculate_damage(&self, action_type: &ActionType) -> (i32, bool) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        let (base_damage, crit_chance) = match action_type {
            ActionType::Attack => (15, 0.2),      // Base 15 damage, 20% crit
            ActionType::Special => (25, 0.15),    // Base 25 damage, 15% crit
            ActionType::Defend => (0, 0.0),       // No damage
            ActionType::Heal => (0, 0.0),         // No damage
        };

        let is_critical = rng.gen::<f32>() < crit_chance;
        let damage = if is_critical {
            (base_damage as f32 * 1.5) as i32
        } else {
            base_damage
        };

        // Add some variance (-20% to +20%)
        let variance = rng.gen_range(-0.2..0.2);
        let final_damage = ((damage as f32) * (1.0 + variance)).max(0.0) as i32;

        (final_damage, is_critical)
    }

    /// Calculate healing amount
    fn calculate_healing(&self) -> i32 {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let base_heal = 20;
        let variance = rng.gen_range(-0.2..0.2);
        ((base_heal as f32) * (1.0 + variance)).max(0.0) as i32
    }

    /// Generate description for an action
    fn generate_description(
        &self,
        actor_id: UserId,
        action_type: &ActionType,
        damage: Option<i32>,
        healing: Option<i32>,
        is_critical: bool,
    ) -> String {
        match action_type {
            ActionType::Attack => {
                if is_critical {
                    format!(
                        "Player {} landed a CRITICAL attack dealing {} damage!",
                        actor_id,
                        damage.unwrap_or(0)
                    )
                } else {
                    format!(
                        "Player {} attacked dealing {} damage",
                        actor_id,
                        damage.unwrap_or(0)
                    )
                }
            }
            ActionType::Special => {
                if is_critical {
                    format!(
                        "Player {} unleashed a DEVASTATING special attack for {} damage!",
                        actor_id,
                        damage.unwrap_or(0)
                    )
                } else {
                    format!(
                        "Player {} used a special attack dealing {} damage",
                        actor_id,
                        damage.unwrap_or(0)
                    )
                }
            }
            ActionType::Defend => {
                format!("Player {} took a defensive stance, reducing incoming damage", actor_id)
            }
            ActionType::Heal => {
                format!(
                    "Player {} healed for {} HP",
                    actor_id,
                    healing.unwrap_or(0)
                )
            }
        }
    }
}

impl<S: FightStorage + 'static> FightServiceTrait for FightService<S> {
    async fn create_fight(
        &self,
        player1_id: UserId,
        player2_id: UserId,
        player1_card_instance_id: CardInstanceId,
        player2_card_instance_id: CardInstanceId,
    ) -> Result<Fight, String> {
        // Validate players are different
        if player1_id == player2_id {
            return Err("Cannot fight yourself".to_string());
        }

        // Check if cards are in active fights
        if self.storage.is_card_in_active_fight(player1_card_instance_id).await? {
            return Err("Player 1's card is already in an active fight".to_string());
        }

        if self.storage.is_card_in_active_fight(player2_card_instance_id).await? {
            return Err("Player 2's card is already in an active fight".to_string());
        }

        // TODO: Fetch actual card stats from card_instance_svc
        // For now, use default HP values
        let player1_max_hp = 100;
        let player2_max_hp = 100;

        let fight = self.storage.create_fight(
            player1_id,
            player2_id,
            player1_card_instance_id,
            player2_card_instance_id,
            player1_max_hp,
            player2_max_hp,
        ).await?;

        Ok(fight)
    }

    async fn start_fight(&self, fight_id: FightId, user_id: UserId) -> Result<Fight, String> {
        let mut fight = self.storage.get_fight(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        // Verify the user is part of this fight
        if fight.player1_id != user_id && fight.player2_id != user_id {
            return Err("You are not part of this fight".to_string());
        }

        // Can only start pending fights
        if fight.status != FightStatus::Pending {
            return Err("Fight is not in pending state".to_string());
        }

        fight.status = FightStatus::InProgress;
        fight.started_at = Some(chrono::Utc::now());
        
        self.storage.update_fight(&fight).await?;

        Ok(fight)
    }

    async fn get_fight(&self, fight_id: FightId) -> Result<Option<Fight>, String> {
        self.storage.get_fight(fight_id).await
    }

    async fn get_fight_with_rounds(&self, fight_id: FightId) -> Result<Option<FightWithRounds>, String> {
        self.storage.get_fight_with_rounds(fight_id).await
    }

    async fn perform_action(
        &self,
        fight_id: FightId,
        user_id: UserId,
        action_type: ActionType,
    ) -> Result<FightRound, String> {
        let mut fight = self.storage.get_fight(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        // Verify it's the player's turn
        if !fight.can_player_act(user_id) {
            return Err("It's not your turn or the fight is not in progress".to_string());
        }

        // Get opponent
        let opponent_id = fight.get_opponent(user_id)
            .ok_or_else(|| "Invalid player".to_string())?;

        let (damage, healing, is_critical, target_id) = match action_type {
            ActionType::Attack | ActionType::Special => {
                let (dmg, crit) = self.calculate_damage(&action_type);
                fight.apply_damage(opponent_id, dmg)?;
                (Some(dmg), None, crit, Some(opponent_id))
            }
            ActionType::Heal => {
                let heal = self.calculate_healing();
                fight.apply_healing(user_id, heal)?;
                (None, Some(heal), false, Some(user_id))
            }
            ActionType::Defend => {
                // Defend reduces next incoming damage (would be tracked in a real implementation)
                (None, None, false, None)
            }
        };

        let description = self.generate_description(user_id, &action_type, damage, healing, is_critical);

        // Check if fight is over
        if fight.is_over() && fight.status == FightStatus::InProgress {
            let winner_id = if fight.player1_hp > 0 {
                fight.player1_id
            } else {
                fight.player2_id
            };
            fight.complete(winner_id);
        } else {
            // Switch turn
            fight.switch_turn();
        }

        // Update fight state
        self.storage.update_fight(&fight).await?;

        // Record the round
        let round = self.storage.add_round(
            fight_id,
            fight.turn_number - 1, // Record the turn that just happened
            user_id,
            action_type,
            target_id,
            damage,
            healing,
            is_critical,
            description,
        ).await?;

        Ok(round)
    }

    async fn forfeit_fight(&self, fight_id: FightId, user_id: UserId) -> Result<Fight, String> {
        let mut fight = self.storage.get_fight(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        // Verify user is part of the fight
        if fight.player1_id != user_id && fight.player2_id != user_id {
            return Err("You are not part of this fight".to_string());
        }

        // Can only forfeit active fights
        if fight.status != FightStatus::InProgress && fight.status != FightStatus::Pending {
            return Err("Can only forfeit active or pending fights".to_string());
        }

        // Determine winner (opponent)
        let winner_id = fight.get_opponent(user_id)
            .ok_or_else(|| "Invalid player".to_string())?;

        fight.complete(winner_id);
        self.storage.update_fight(&fight).await?;

        Ok(fight)
    }

    async fn get_user_fights(&self, user_id: UserId, limit: i64) -> Result<Vec<FightSummary>, String> {
        self.storage.get_user_fights(user_id, limit).await
    }

    async fn get_active_fights(&self, limit: i64) -> Result<Vec<FightSummary>, String> {
        self.storage.get_active_fights(limit).await
    }

    async fn get_user_stats(&self, user_id: UserId) -> Result<FightStats, String> {
        self.storage.get_user_stats(user_id).await
    }
}
