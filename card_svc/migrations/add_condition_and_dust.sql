-- Migration: Add condition column to cards table and create user_dust table
-- Run this if you have an existing cards table without the condition column

-- Add condition column to existing cards table
ALTER TABLE cards 
ADD COLUMN IF NOT EXISTS condition TEXT NOT NULL DEFAULT 'near_mint';

-- Create user_dust table for tracking dust balances
CREATE TABLE IF NOT EXISTS user_dust (
    user_id BIGINT PRIMARY KEY,
    dust_amount BIGINT NOT NULL DEFAULT 0
);

-- Optional: Add index for faster lookups
CREATE INDEX IF NOT EXISTS idx_cards_condition ON cards(condition);
CREATE INDEX IF NOT EXISTS idx_cards_rarity ON cards(rarity);

-- Optional: Add check constraints to ensure valid values
ALTER TABLE cards 
ADD CONSTRAINT IF NOT EXISTS check_condition 
CHECK (condition IN ('damaged', 'played', 'lightly_played', 'excellent', 'near_mint', 'mint'));

ALTER TABLE cards 
ADD CONSTRAINT IF NOT EXISTS check_rarity 
CHECK (rarity IN ('common', 'uncommon', 'rare', 'epic', 'legendary'));

ALTER TABLE user_dust
ADD CONSTRAINT IF NOT EXISTS check_dust_non_negative
CHECK (dust_amount >= 0);
