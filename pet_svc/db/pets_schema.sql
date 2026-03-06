-- Pet System Database Schema

-- Table for storing pet definitions/templates with stat ranges
CREATE TABLE IF NOT EXISTS pets (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    hp_min INTEGER NOT NULL CHECK (hp_min > 0),
    hp_max INTEGER NOT NULL CHECK (hp_max >= hp_min),
    attack_min INTEGER NOT NULL CHECK (attack_min > 0),
    attack_max INTEGER NOT NULL CHECK (attack_max >= attack_min),
    defense_min INTEGER NOT NULL CHECK (defense_min > 0),
    defense_max INTEGER NOT NULL CHECK (defense_max >= defense_min),
    speed_min INTEGER NOT NULL CHECK (speed_min > 0),
    speed_max INTEGER NOT NULL CHECK (speed_max >= speed_min),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_pets_name ON pets(name);
