use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type UserId = i64;
pub type FightId = i64;
pub type RoundId = i64;
pub type CardInstanceId = i64;
pub type TeamId = i64;
pub type FightPlayerId = i64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
pub enum FightStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}

impl std::fmt::Display for FightStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FightStatus::Pending => write!(f, "pending"),
            FightStatus::InProgress => write!(f, "in_progress"),
            FightStatus::Completed => write!(f, "completed"),
            FightStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
pub enum ActionType {
    Attack,
    Defend,
    Special,
    Heal,
}

impl std::fmt::Display for ActionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionType::Attack => write!(f, "attack"),
            ActionType::Defend => write!(f, "defend"),
            ActionType::Special => write!(f, "special"),
            ActionType::Heal => write!(f, "heal"),
        }
    }

/// Represents a team in a fight
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FightTeam {
    pub id: TeamId,
    pub fight_id: FightId,
    pub team_number: i32,
    pub team_name: String,
    pub is_eliminated: bool,
    pub created_at: DateTime<Utc>,
}

/// Represents a player (character) in a fight
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FightPlayer {
    pub id: FightPlayerId,
    pub fight_id: FightId,
    pub team_id: TeamId,
    pub user_id: UserId,
    pub card_instance_id: CardInstanceId,
    pub current_hp: i32,
    pub max_hp: i32,
    pub is_alive: bool,
    pub position: i32, // Turn order position within team
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl FightPlayer {
    /// Apply damage to this player
    pub fn take_damage(&mut self, damage: i32) {
        self.current_hp = (self.current_hp - damage).max(0);
        if self.current_hp == 0 {
            self.is_alive = false;
        }
        self.updated_at = Utc::now();
    }

    /// Heal this player
    pub fn heal(&mut self, amount: i32) {
        self.current_hp = (self.current_hp + amount).min(self.max_hp);
        self.updated_at = Utc::now();
    }

    /// Check if player can act
    pub fn can_act(&self) -> bool {
        self.is_alive
    }
}

/// Represents a fight between multiple teams
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Fight {
    pub id: FightId,
    pub name: String,
    pub current_player_id: Option<FightPlayerId>,
    pub turn_number: i32,
    pub status: FightStatus,
    pub winning_team_id: Option<TeamId>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Fight {
    pub fn new(id: FightId, name: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            name,
            current_player_id: None,
            turn_number: 1,
            status: FightStatus::Pending,
            winning_team_id: None,
            started_at: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Check if fight is over
    pub fn is_over(&self) -> bool {
        self.status == FightStatus::Completed || self.status == FightStatus::Cancelled
    }

    /// Mark fight as completed
    pub fn complete(&mut self, winning_team_id: TeamId) {
        self.status = FightStatus::Completed;
        self.winning_team_id = Some(winning_team_id);
        self.completed_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Start the fight
    pub fn start(&mut self, first_player_id: FightPlayerId) {
        self.status = FightStatus::InProgress;
        self.current_player_id = Some(first_player_id);
        self.started_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Advance to next turn
    pub fn next_turn(&mut self, next_player_id: FightPlayerId) {
        self.current_player_id = Some(next_player_id);
        self.turn_number += 1;
        self.updated_at = Utc::now();
    }
}

/// Represents a single round/action in a fight
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FightRound {
    pub id: RoundId,
    pub fight_id: FightId,
    pub round_number: i32,
    pub actor_player_id: FightPlayerId,
    pub action_type: ActionType,
    pub target_player_id: Option<FightPlayerId>,
    pub damage_dealt: Option<i32>,
    pub healing_done: Option<i32>,
    pub was_critical: bool,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

impl FightRound {
    pub fn new(
        id: RoundId,
        fight_id: FightId,
        round_number: i32,
        actor_player_id: FightPlayerId,
        action_type: ActionType,
        target_player_id: Option<FightPlayerId>,
        damage_dealt: Option<i32>,
        healing_done: Option<i32>,
        was_critical: bool,
        description: String,
    ) -> Self {
        Self {
            id,
            fight_id,
            round_number,
            actor_player_id,
            action_type,
            target_player_id,
            damage_dealt,
            healing_done,
            was_critical,
            description,
            created_at: Utc::now(),
        }
    }
}

/// Complete fight state with all teams and players
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FightState {
    pub fight: Fight,
    pub teams: Vec<FightTeamWithPlayers>,
}

/// Team with its players
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FightTeamWithPlayers {
    #[serde(flatten)]
    pub team: FightTeam,
    pub players: Vec<FightPlayer>,
}

impl FightTeamWithPlayers {
    /// Check if all players in the team are dead
    pub fn is_eliminated(&self) -> bool {
        self.players.iter().all(|p| !p.is_alive)
    }

    /// Get alive players
    pub fn alive_players(&self) -> Vec<&FightPlayer> {
        self.players.iter().filter(|p| p.is_alive).collect()
    }
}

/// Full fight details including all rounds
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FightWithRounds {
    pub fight: Fight,
    pub teams: Vec<FightTeamWithPlayers>,
    pub rounds: Vec<FightRound>,
}

/// Player fight statistics
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FightStats {
    pub user_id: UserId,
    pub total_fights: i64,
    pub wins: i64,
    pub losses: i64,
    pub win_rate: f64,
    pub total_damage_dealt: i64,
    pub total_healing_done: i64,
}

/// Summary of a fight for list views
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FightSummary {
    pub id: FightId,
    pub name: String,
    pub status: FightStatus,
    pub winning_team_id: Option<TeamId>,
    pub turn_number: i32,
    pub team_count: i64,
    pub total_players: i64,
    pub created_at: DateTime<Utc>,
}

/// Request to create a team
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamSetup {
    pub team_name: String,
    pub players: Vec<PlayerSetup>,
}

/// Request to add a player to a team
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSetup {
    pub user_id: UserId,
    pub card_instance_id: CardInstanceId,
    pub max_hp: Option<i32>, // Optional, defaults to 100
}
