use crate::{
    ActionType, CardInstanceId, Fight, FightId, FightPlayer, FightPlayerId, FightRound, FightStats, 
    FightStatus, FightSummary, FightState, FightTeam, FightTeamWithPlayers, FightWithRounds, 
    TeamId, TeamSetup, UserId,
};
use sqlx::{PgPool, Row};
use std::future::Future;

pub trait FightStorage: Send + Sync + Clone {
    /// Create a new fight with teams and players
    fn create_fight(
        &self,
        name: String,
        teams: Vec<TeamSetup>,
    ) -> impl Future<Output = Result<FightState, String>> + Send;

    /// Get fight by ID
    fn get_fight(&self, fight_id: FightId) -> impl Future<Output = Result<Option<Fight>, String>> + Send;

    /// Get complete fight state with teams and players
    fn get_fight_state(&self, fight_id: FightId) -> impl Future<Output = Result<Option<FightState>, String>> + Send;

    /// Get fight with all rounds
    fn get_fight_with_rounds(
        &self,
        fight_id: FightId,
    ) -> impl Future<Output = Result<Option<FightWithRounds>, String>> + Send;

    /// Update fight state
    fn update_fight(&self, fight: &Fight) -> impl Future<Output = Result<(), String>> + Send;

    /// Update player state
    fn update_player(&self, player: &FightPlayer) -> impl Future<Output = Result<(), String>> + Send;

    /// Update team elimination status
    fn update_team_elimination(&self, team_id: TeamId, is_eliminated: bool) -> impl Future<Output = Result<(), String>> + Send;

    /// Get player by ID
    fn get_player(&self, player_id: FightPlayerId) -> impl Future<Output = Result<Option<FightPlayer>, String>> + Send;

    /// Get all players in a fight
    fn get_fight_players(&self, fight_id: FightId) -> impl Future<Output = Result<Vec<FightPlayer>, String>> + Send;

    /// Get all teams in a fight
    fn get_fight_teams(&self, fight_id: FightId) -> impl Future<Output = Result<Vec<FightTeam>, String>> + Send;

    /// Get players for a specific team
    fn get_team_players(&self, team_id: TeamId) -> impl Future<Output = Result<Vec<FightPlayer>, String>> + Send;

    /// Add a fight round/action
    fn add_round(
        &self,
        fight_id: FightId,
        round_number: i32,
        actor_player_id: FightPlayerId,
        action_type: ActionType,
        target_player_id: Option<FightPlayerId>,
        damage_dealt: Option<i32>,
        healing_done: Option<i32>,
        was_critical: bool,
        description: String,
    ) -> impl Future<Output = Result<FightRound, String>> + Send;

    /// Get all rounds for a fight
    fn get_rounds(&self, fight_id: FightId) -> impl Future<Output = Result<Vec<FightRound>, String>> + Send;

    /// Get fights for a specific user
    fn get_user_fights(&self, user_id: UserId, limit: i64) -> impl Future<Output = Result<Vec<FightSummary>, String>> + Send;

    /// Get active fights
    fn get_active_fights(&self, limit: i64) -> impl Future<Output = Result<Vec<FightSummary>, String>> + Send;

    /// Get fight statistics for a user
    fn get_user_stats(&self, user_id: UserId) -> impl Future<Output = Result<FightStats, String>> + Send;

    /// Check if a card is currently in an active fight
    fn is_card_in_active_fight(&self, card_instance_id: CardInstanceId) -> impl Future<Output = Result<bool, String>> + Send;
}

#[derive(Clone)]
pub struct PostgresFightStorage {
    pool: PgPool,
}

impl PostgresFightStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl FightStorage for PostgresFightStorage {
    async fn create_fight(
        &self,
        name: String,
        teams: Vec<TeamSetup>,
    ) -> Result<FightState, String> {
        let mut tx = self.pool.begin().await
            .map_err(|e| format!("Failed to start transaction: {}", e))?;

        // Create the fight
        let fight = sqlx::query_as::<_, Fight>(
            "INSERT INTO fights (name, status) VALUES ($1, $2) RETURNING *"
        )
        .bind(&name)
        .bind(FightStatus::Pending)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| format!("Failed to create fight: {}", e))?;

        let mut team_structures = Vec::new();

        // Create teams and players
        for (team_idx, team_setup) in teams.iter().enumerate() {
            let team = sqlx::query_as::<_, FightTeam>(
                r#"
                INSERT INTO fight_teams (fight_id, team_number, team_name)
                VALUES ($1, $2, $3)
                RETURNING *
                "#
            )
            .bind(fight.id)
            .bind(team_idx as i32 + 1)
            .bind(&team_setup.team_name)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| format!("Failed to create team: {}", e))?;

            let mut players = Vec::new();
            for (player_idx, player_setup) in team_setup.players.iter().enumerate() {
                let max_hp = player_setup.max_hp.unwrap_or(100);
                let player = sqlx::query_as::<_, FightPlayer>(
                    r#"
                    INSERT INTO fight_players 
                        (fight_id, team_id, user_id, card_instance_id, current_hp, max_hp, position)
                    VALUES ($1, $2, $3, $4, $5, $6, $7)
                    RETURNING *
                    "#
                )
                .bind(fight.id)
                .bind(team.id)
                .bind(player_setup.user_id)
                .bind(player_setup.card_instance_id)
                .bind(max_hp)
                .bind(max_hp)
                .bind(player_idx as i32)
                .fetch_one(&mut *tx)
                .await
                .map_err(|e| format!("Failed to create player: {}", e))?;

                players.push(player);
            }

            team_structures.push(FightTeamWithPlayers { team, players });
        }

        tx.commit().await
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;

        Ok(FightState {
            fight,
            teams: team_structures,
        })
    }

    async fn get_fight(&self, fight_id: FightId) -> Result<Option<Fight>, String> {
        let result = sqlx::query_as::<_, Fight>("SELECT * FROM fights WHERE id = $1")
            .bind(fight_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("Failed to get fight: {}", e))?;

        Ok(result)
    }

    async fn get_fight_state(&self, fight_id: FightId) -> Result<Option<FightState>, String> {
        let fight = match self.get_fight(fight_id).await? {
            Some(f) => f,
            None => return Ok(None),
        };

        let teams = self.get_fight_teams(fight_id).await?;
        let mut team_structures = Vec::new();

        for team in teams {
            let players = self.get_team_players(team.id).await?;
            team_structures.push(FightTeamWithPlayers { team, players });
        }

        Ok(Some(FightState {
            fight,
            teams: team_structures,
        }))
    }

    async fn get_fight_with_rounds(&self, fight_id: FightId) -> Result<Option<FightWithRounds>, String> {
        let state = match self.get_fight_state(fight_id).await? {
            Some(s) => s,
            None => return Ok(None),
        };

        let rounds = self.get_rounds(fight_id).await?;

        Ok(Some(FightWithRounds {
            fight: state.fight,
            teams: state.teams,
            rounds,
        }))
    }

    async fn update_fight(&self, fight: &Fight) -> Result<(), String> {
        sqlx::query(
            r#"
            UPDATE fights 
            SET 
                current_player_id = $2,
                turn_number = $3,
                status = $4,
                winning_team_id = $5,
                started_at = $6,
                completed_at = $7,
                updated_at = $8
            WHERE id = $1
            "#,
        )
        .bind(fight.id)
        .bind(fight.current_player_id)
        .bind(fight.turn_number)
        .bind(&fight.status)
        .bind(fight.winning_team_id)
        .bind(fight.started_at)
        .bind(fight.completed_at)
        .bind(fight.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update fight: {}", e))?;

        Ok(())
    }

    async fn update_player(&self, player: &FightPlayer) -> Result<(), String> {
        sqlx::query(
            r#"
            UPDATE fight_players
            SET current_hp = $2, is_alive = $3, updated_at = $4
            WHERE id = $1
            "#
        )
        .bind(player.id)
        .bind(player.current_hp)
        .bind(player.is_alive)
        .bind(player.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update player: {}", e))?;

        Ok(())
    }

    async fn update_team_elimination(&self, team_id: TeamId, is_eliminated: bool) -> Result<(), String> {
        sqlx::query("UPDATE fight_teams SET is_eliminated = $2 WHERE id = $1")
            .bind(team_id)
            .bind(is_eliminated)
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to update team: {}", e))?;

        Ok(())
    }

    async fn get_player(&self, player_id: FightPlayerId) -> Result<Option<FightPlayer>, String> {
        let player = sqlx::query_as::<_, FightPlayer>("SELECT * FROM fight_players WHERE id = $1")
            .bind(player_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("Failed to get player: {}", e))?;

        Ok(player)
    }

    async fn get_fight_players(&self, fight_id: FightId) -> Result<Vec<FightPlayer>, String> {
        let players = sqlx::query_as::<_, FightPlayer>(
            "SELECT * FROM fight_players WHERE fight_id = $1 ORDER BY team_id, position"
        )
        .bind(fight_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get fight players: {}", e))?;

        Ok(players)
    }

    async fn get_fight_teams(&self, fight_id: FightId) -> Result<Vec<FightTeam>, String> {
        let teams = sqlx::query_as::<_, FightTeam>(
            "SELECT * FROM fight_teams WHERE fight_id = $1 ORDER BY team_number"
        )
        .bind(fight_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get teams: {}", e))?;

        Ok(teams)
    }

    async fn get_team_players(&self, team_id: TeamId) -> Result<Vec<FightPlayer>, String> {
        let players = sqlx::query_as::<_, FightPlayer>(
            "SELECT * FROM fight_players WHERE team_id = $1 ORDER BY position"
        )
        .bind(team_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get team players: {}", e))?;

        Ok(players)
    }

    async fn add_round(
        &self,
        fight_id: FightId,
        round_number: i32,
        actor_player_id: FightPlayerId,
        action_type: ActionType,
        target_player_id: Option<FightPlayerId>,
        damage_dealt: Option<i32>,
        healing_done: Option<i32>,
        was_critical: bool,
        description: String,
    ) -> Result<FightRound, String> {
        let result = sqlx::query_as::<_, FightRound>(
            r#"
            INSERT INTO fight_rounds (
                fight_id, round_number, actor_player_id, action_type,
                target_player_id, damage_dealt, healing_done, was_critical, description
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
        )
        .bind(fight_id)
        .bind(round_number)
        .bind(actor_player_id)
        .bind(action_type)
        .bind(target_player_id)
        .bind(damage_dealt)
        .bind(healing_done)
        .bind(was_critical)
        .bind(description)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to add round: {}", e))?;

        Ok(result)
    }

    async fn get_rounds(&self, fight_id: FightId) -> Result<Vec<FightRound>, String> {
        let rounds = sqlx::query_as::<_, FightRound>(
            "SELECT * FROM fight_rounds WHERE fight_id = $1 ORDER BY round_number ASC",
        )
        .bind(fight_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get rounds: {}", e))?;

        Ok(rounds)
    }

    async fn get_user_fights(&self, user_id: UserId, limit: i64) -> Result<Vec<FightSummary>, String> {
        let fights = sqlx::query_as::<_, FightSummary>(
            r#"
            SELECT DISTINCT
                f.id, f.name, f.status, f.winning_team_id, f.turn_number, f.created_at,
                (SELECT COUNT(*) FROM fight_teams WHERE fight_id = f.id) as team_count,
                (SELECT COUNT(*) FROM fight_players WHERE fight_id = f.id) as total_players
            FROM fights f
            JOIN fight_players fp ON f.id = fp.fight_id
            WHERE fp.user_id = $1
            ORDER BY f.created_at DESC
            LIMIT $2
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get user fights: {}", e))?;

        Ok(fights)
    }

    async fn get_active_fights(&self, limit: i64) -> Result<Vec<FightSummary>, String> {
        let fights = sqlx::query_as::<_, FightSummary>(
            r#"
            SELECT 
                f.id, f.name, f.status, f.winning_team_id, f.turn_number, f.created_at,
                (SELECT COUNT(*) FROM fight_teams WHERE fight_id = f.id) as team_count,
                (SELECT COUNT(*) FROM fight_players WHERE fight_id = f.id) as total_players
            FROM fights f
            WHERE f.status IN ('pending', 'in_progress')
            ORDER BY f.created_at DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to get active fights: {}", e))?;

        Ok(fights)
    }

    async fn get_user_stats(&self, user_id: UserId) -> Result<FightStats, String> {
        let stats = sqlx::query(
            r#"
            SELECT 
                $1 as user_id,
                COUNT(DISTINCT f.id) as total_fights,
                COUNT(DISTINCT f.id) FILTER (
                    WHERE f.winning_team_id IN (
                        SELECT team_id FROM fight_players 
                        WHERE user_id = $1 AND fight_id = f.id
                    )
                ) as wins,
                COUNT(DISTINCT f.id) FILTER (
                    WHERE f.status = 'completed' 
                    AND f.winning_team_id NOT IN (
                        SELECT team_id FROM fight_players 
                        WHERE user_id = $1 AND fight_id = f.id
                    )
                ) as losses,
                CASE 
                    WHEN COUNT(DISTINCT f.id) > 0 
                    THEN COUNT(DISTINCT f.id) FILTER (
                        WHERE f.winning_team_id IN (
                            SELECT team_id FROM fight_players 
                            WHERE user_id = $1 AND fight_id = f.id
                        )
                    )::float / COUNT(DISTINCT f.id)::float 
                    ELSE 0.0 
                END as win_rate,
                COALESCE(SUM(r.damage_dealt), 0) as total_damage_dealt,
                COALESCE(SUM(r.healing_done), 0) as total_healing_done
            FROM fights f
            JOIN fight_players fp ON f.id = fp.fight_id
            LEFT JOIN fight_rounds r ON r.actor_player_id = fp.id
            WHERE fp.user_id = $1 AND f.status = 'completed'
            "#,
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to get user stats: {}", e))?;

        let stats = FightStats {
            user_id: stats.get("user_id"),
            total_fights: stats.get("total_fights"),
            wins: stats.get("wins"),
            losses: stats.get("losses"),
            win_rate: stats.get("win_rate"),
            total_damage_dealt: stats.get("total_damage_dealt"),
            total_healing_done: stats.get("total_healing_done"),
        };

        Ok(stats)
    }

    async fn is_card_in_active_fight(&self, card_instance_id: CardInstanceId) -> Result<bool, String> {
        let result = sqlx::query(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM fight_players fp
                JOIN fights f ON fp.fight_id = f.id
                WHERE fp.card_instance_id = $1
                    AND f.status IN ('pending', 'in_progress')
            ) as exists
            "#,
        )
        .bind(card_instance_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to check card status: {}", e))?;

        Ok(result.get("exists"))
    }
}
