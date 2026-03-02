-- Migration to add missing columns to cards table
-- Run this migration to fix the "column description does not exist" error

ALTER TABLE cards ADD COLUMN IF NOT EXISTS description TEXT NOT NULL DEFAULT '';
ALTER TABLE cards ADD COLUMN IF NOT EXISTS rarity TEXT NOT NULL DEFAULT 'common';
ALTER TABLE cards ADD COLUMN IF NOT EXISTS image_url TEXT;

-- Add constraint if it doesn't exist
DO $$ 
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'check_card_rarity'
    ) THEN
        ALTER TABLE cards ADD CONSTRAINT check_card_rarity 
        CHECK (rarity IN ('common', 'uncommon', 'rare', 'epic', 'legendary'));
    END IF;
END $$;
