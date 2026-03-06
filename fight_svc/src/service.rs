use crate::{
    ActionType, FightId, FightPlayer, FightPlayerId, FightRound, FightState, FightStats,
    FightStatus, FightStorage, FightSummary, FightTeamWithPlayers, FightWithRounds, TeamId,
    TeamSetup, UserId,
};
use std::future::Future;
use std::sync::Arc;

pub trait FightServiceTrait: Send + Sync {
    /// Create a new fight with multiple teams
    fn create_fight(
        &self,
        name: String,
        teams: Vec<TeamSetup>,
    ) -> impl Future<Output = Result<FightState, String>> + Send;

    /// Start a pending fight
    fn start_fight(&self, fight_id: FightId) -> impl Future<Output = Result<FightState, String>> + Send;

    /// Get fight state
    fn get_fight_state(&self, fight_id: FightId) -> impl Future<Output = Result<Option<FightState>, String>> + Send;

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
        target_player_id: Option<FightPlayerId>,
    ) -> impl Future<Output = Result<FightRound, String>> + Send;

    /// Forfeit - entire team forfeits
    fn forfeit_team(&self, fight_id: FightId, user_id: UserId) -> impl Future<Output = Result<FightState, String>> + Send;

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
        target_id: Option<UserId>,
        damage: Option<i32>,
        healing: Option<i32>,
        is_critical: bool,
    ) -> String {
        match action_type {
            ActionType::Attack => {
                if is_critical {
                    format!(
                        "Player {} landed a CRITICAL  attack on Player {} dealing {} damage!",
                        actor_id,
                        target_id.unwrap_or(0),
                        damage.unwrap_or(0)
                    )
                } else {
                    format!(
                        "Player {} attacked Player {} dealing {} damage",
                        actor_id,
                        target_id.unwrap_or(0),
                        damage.unwrap_or(0)
                    )
                }
            }
            ActionType::Special => {
                if is_critical {
                    format!(
                        "Player {} unleashed a DEVASTATING special attack on Player {} for {} damage!",
                        actor_id,
                        target_id.unwrap_or(0),
                        damage.unwrap_or(0)
                    )
                } else {
                    format!(
                        "Player {} used a special attack on Player {} dealing {} damage",
                        actor_id,
                        target_id.unwrap_or(0),
                        damage.unwrap_or(0)
                    )
                }
            }
            ActionType::Defend => {
                format!("Player {} took a defensive stance", actor_id)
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

    /// Get next player in turn order
    async fn get_next_player(&self, state: &FightState) -> Result<Option<FightPlayerId>, String> {
        // Get all alive players from all teams
        let mut all_alive_players: Vec<&FightPlayer> = state.teams
            .iter()
            .flat_map(|team| team.alive_players())
            .collect();

        if all_alive_players.is_empty() {
            return Ok(None);
        }

        // Sort by team_id and position for consistent turn order
        all_alive_players.sort_by_key(|p| (p.team_id, p.position));

        // Find current player and get next
        if let Some(current_id) = state.fight.current_player_id {
            if let Some(current_pos) = all_alive_players.iter().position(|p| p.id == current_id) {
                let next_pos = (current_pos + 1) % all_alive_players.len();
                return Ok(Some(all_alive_players[next_pos].id));
            }
        }

        // Default to first player
        Ok(Some(all_alive_players[0].id))
    }

    /// Check if fight is over and determine winner
    async fn check_fight_completion(&self, state: &FightState) -> Option<TeamId> {
        let alive_teams: Vec<&FightTeamWithPlayers> = state.teams
            .iter()
            .filter(|team| !team.is_eliminated())
            .collect();

        if alive_teams.len() == 1 {
            Some(alive_teams[0].team.id)
        } else if alive_teams.is_empty() {
            // Draw - return first team
            state.teams.first().map(|t| t.team.id)
        } else {
            None
        }
    }

    /// Find player by user_id in the fight state
    fn find_player_by_user<'a>(&self, state: &'a FightState, user_id: UserId) -> Option<&'a FightPlayer> {
        state.teams
            .iter()
            .flat_map(|team| &team.players)
            .find(|p| p.user_id == user_id)
    }
}

impl<S: FightStorage + 'static> FightServiceTrait for FightService<S> {
    async fn create_fight(
        &self,
        name: String,
        teams: Vec<TeamSetup>,
    ) -> Result<FightState, String> {
        // Validate we have at least 2 teams
        if teams.len() < 2 {
            return Err("Need at least 2 teams for a fight".to_string());
        }

        // Validate each team has at least 1 player
        for (idx, team) in teams.iter().enumerate() {
            if team.players.is_empty() {
                return Err(format!("Team {} must have at least 1 player", idx + 1));
            }
        }

        // Check all cards are not in active fights
        for team in &teams {
            for player in &team.players {
                if self.storage.is_card_in_active_fight(player.card_instance_id).await? {
                    return Err(format!(
                        "Card {} is already in an active fight",
                        player.card_instance_id
                    ));
                }
            }
        }

        self.storage.create_fight(name, teams).await
    }

    async fn start_fight(&self, fight_id: FightId) -> Result<FightState, String> {
        let mut state = self.storage.get_fight_state(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        if state.fight.status != FightStatus::Pending {
            return Err("Fight is not in pending state".to_string());
        }

        // Get first player to start
        let first_player = self.get_next_player(&state).await?
            .ok_or_else(|| "No players available".to_string())?;

        state.fight.start(first_player);
        self.storage.update_fight(&state.fight).await?;

        Ok(state)
    }

    async fn get_fight_state(&self, fight_id: FightId) -> Result<Option<FightState>, String> {
        self.storage.get_fight_state(fight_id).await
    }

    async fn get_fight_with_rounds(&self, fight_id: FightId) -> Result<Option<FightWithRounds>, String> {
        self.storage.get_fight_with_rounds(fight_id).await
    }

    async fn perform_action(
        &self,
        fight_id: FightId,
        user_id: UserId,
        action_type: ActionType,
        target_player_id: Option<FightPlayerId>,
    ) -> Result<FightRound, String> {
        let state = self.storage.get_fight_state(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        // Check fight is in progress
        if state.fight.status != FightStatus::InProgress {
            return Err("Fight is not in progress".to_string());
        }

        // Find the acting player
        let actor = self.find_player_by_user(&state, user_id)
            .ok_or_else(|| "User not in this fight".to_string())?;

        // Verify it's their turn
        if Some(actor.id) != state.fight.current_player_id {
            return Err("It's not your turn".to_string());
        }

        // Verify actor is alive
        if !actor.is_alive {
            return Err("Your character is defeated".to_string());
        }

        let actor_id = actor.id;
        let actor_user_id = actor.user_id;
        let actor_team_id = actor.team_id;

        // Process the action
        let (damage, healing, is_critical, target_id, target_user_id) = match action_type {
            ActionType::Attack | ActionType::Special => {
                let target_id = target_player_id
                    .ok_or_else(|| "Target required for attack".to_string())?;
                
                let mut target = self.storage.get_player(target_id).await?
                    .ok_or_else(|| "Target not found".to_string())?;

                // Verify target is not on same team
                if target.team_id == actor_team_id {
                    return Err("Cannot attack teammates".to_string());
                }

                // Verify target is alive
                if !target.is_alive {
                    return Err("Target is already defeated".to_string());
                }

                let (dmg, crit) = self.calculate_damage(&action_type);
                target.take_damage(dmg);
                self.storage.update_player(&target).await?;

                (Some(dmg), None, crit, Some(target.id), Some(target.user_id))
            }
            ActionType::Heal => {
                let heal = self.calculate_healing();
                let mut actor_mut = self.storage.get_player(actor_id).await?
                    .ok_or_else(|| "Actor not found".to_string())?;
                
                actor_mut.heal(heal);
                self.storage.update_player(&actor_mut).await?;

                (None, Some(heal), false, Some(actor_id), Some(actor_user_id))
            }
            ActionType::Defend => {
                // Defend action (could reduce next incoming damage)
                (None, None, false, None, None)
            }
        };

        let description = self.generate_description(
            actor_user_id,
            &action_type,
             target_user_id,
            damage,
            healing,
            is_critical,
        );

        // Check if any teams are eliminated
        for team in &state.teams {
            if team.is_eliminated() && !team.team.is_eliminated {
                self.storage.update_team_elimination(team.team.id, true).await?;
            }
        }

        // Check if fight is complete
        let mut state = self.storage.get_fight_state(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        if let Some(winning_team_id) = self.check_fight_completion(&state).await {
            state.fight.complete(winning_team_id);
            self.storage.update_fight(&state.fight).await?;
        } else {
            // Get next player and advance turn
            if let Some(next_player_id) = self.get_next_player(&state).await? {
                state.fight.next_turn(next_player_id);
                self.storage.update_fight(&state.fight).await?;
            }
        }

        // Record the round
        let round = self.storage.add_round(
            fight_id,
            state.fight.turn_number,
            actor_id,
            action_type,
            target_id,
            damage,
            healing,
            is_critical,
            description,
        ).await?;

        Ok(round)
    }

    async fn forfeit_team(&self, fight_id: FightId, user_id: UserId) -> Result<FightState, String> {
        let mut state = self.storage.get_fight_state(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        // Find user's team
        let user_team_id = self.find_player_by_user(&state, user_id)
            .ok_or_else(|| "User not in this fight".to_string())?
            .team_id;

        // Mark all team members as defeated
        for team in &mut state.teams {
            if team.team.id == user_team_id {
                for player in &mut team.players {
                    player.current_hp = 0;
                    player.is_alive = false;
                    self.storage.update_player(player).await?;
                }
            }
        }

        // Mark team as eliminated
        self.storage.update_team_elimination(user_team_id, true).await?;

        // Determine winner
        let mut state = self.storage.get_fight_state(fight_id).await?
            .ok_or_else(|| "Fight not found".to_string())?;

        if let Some(winning_team_id) = self.check_fight_completion(&state).await {
            state.fight.complete(winning_team_id);
            self.storage.update_fight(&state.fight).await?;
        }

        Ok(state)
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
