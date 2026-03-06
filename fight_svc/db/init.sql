-- Fight System Database Schema (Team-Based Multi-Player)

-- Fights table (main fight container)
CREATE TABLE IF NOT EXISTS fights (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    current_player_id BIGINT,
    turn_number INT NOT NULL DEFAULT 1,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    winning_team_id BIGINT,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Fight teams table
CREATE TABLE IF NOT EXISTS fight_teams (
    id BIGSERIAL PRIMARY KEY,
    fight_id BIGINT NOT NULL REFERENCES fights(id) ON DELETE CASCADE,
    team_number INT NOT NULL,
    team_name VARCHAR(255) NOT NULL,
    is_eliminated BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT unique_team_per_fight UNIQUE(fight_id, team_number),
    CONSTRAINT check_team_number CHECK (team_number > 0)
);

-- Fight players table (characters in the fight)
CREATE TABLE IF NOT EXISTS fight_players (
    id BIGSERIAL PRIMARY KEY,
    fight_id BIGINT NOT NULL REFERENCES fights(id) ON DELETE CASCADE,
    team_id BIGINT NOT NULL REFERENCES fight_teams(id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL,
    card_instance_id BIGINT NOT NULL,
    current_hp INT NOT NULL,
    max_hp INT NOT NULL,
    is_alive BOOLEAN NOT NULL DEFAULT TRUE,
    position INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT check_positive_hp CHECK (max_hp > 0 AND current_hp >= 0 AND current_hp <= max_hp)
);

-- Fight rounds/actions table
CREATE TABLE IF NOT EXISTS fight_rounds (
    id BIGSERIAL PRIMARY KEY,
    fight_id BIGINT NOT NULL REFERENCES fights(id) ON DELETE CASCADE,
    round_number INT NOT NULL,
    actor_player_id BIGINT NOT NULL REFERENCES fight_players(id) ON DELETE CASCADE,
    action_type VARCHAR(20) NOT NULL,
    target_player_id BIGINT REFERENCES fight_players(id) ON DELETE CASCADE,
    damage_dealt INT,
    healing_done INT,
    was_critical BOOLEAN NOT NULL DEFAULT FALSE,
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT check_positive_damage CHECK (damage_dealt IS NULL OR damage_dealt >= 0),
    CONSTRAINT check_positive_healing CHECK (healing_done IS NULL OR healing_done >= 0)
);

-- Add foreign key constraint for current_player_id after fight_players table is created
ALTER TABLE fights 
DROP CONSTRAINT IF EXISTS fk_current_player,
ADD CONSTRAINT fk_current_player 
FOREIGN KEY (current_player_id) REFERENCES fight_players(id) ON DELETE SET NULL;

ALTER TABLE fights
DROP CONSTRAINT IF EXISTS fk_winning_team,
ADD CONSTRAINT fk_winning_team
FOREIGN KEY (winning_team_id) REFERENCES fight_teams(id) ON DELETE SET NULL;

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_fights_status ON fights(status);
CREATE INDEX IF NOT EXISTS idx_fights_created_at ON fights(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_fights_current_player ON fights(current_player_id);

CREATE INDEX IF NOT EXISTS idx_fight_teams_fight_id ON fight_teams(fight_id);
CREATE INDEX IF NOT EXISTS idx_fight_teams_eliminated ON fight_teams(is_eliminated);

CREATE INDEX IF NOT EXISTS idx_fight_players_fight_id ON fight_players(fight_id);
CREATE INDEX IF NOT EXISTS idx_fight_players_team_id ON fight_players(team_id);
CREATE INDEX IF NOT EXISTS idx_fight_players_user_id ON fight_players(user_id);
CREATE INDEX IF NOT EXISTS idx_fight_players_card ON fight_players(card_instance_id);
CREATE INDEX IF NOT EXISTS idx_fight_players_alive ON fight_players(is_alive);

CREATE INDEX IF NOT EXISTS idx_fight_rounds_fight_id ON fight_rounds(fight_id);
CREATE INDEX IF NOT EXISTS idx_fight_rounds_actor ON fight_rounds(actor_player_id);
CREATE INDEX IF NOT EXISTS idx_fight_rounds_round_number ON fight_rounds(fight_id, round_number);

-- Composite index for active fight queries
CREATE INDEX IF NOT EXISTS idx_fights_active ON fights(status, created_at DESC) 
WHERE status IN ('pending', 'in_progress');

-- Comments
COMMENT ON TABLE fights IS 'Stores fight/battle instances with multiple teams';
COMMENT ON TABLE fight_teams IS 'Teams participating in fights';
COMMENT ON TABLE fight_players IS 'Individual players/characters in fights';
COMMENT ON TABLE fight_rounds IS 'Stores individual actions/rounds within fights';

COMMENT ON COLUMN fights.status IS 'Fight status: pending, in_progress, completed, cancelled';
COMMENT ON COLUMN fight_rounds.action_type IS 'Action type: attack, defend, special, heal';
COMMENT ON COLUMN fight_rounds.was_critical IS 'Whether this action was a critical hit';
