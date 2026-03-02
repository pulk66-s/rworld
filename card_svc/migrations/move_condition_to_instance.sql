-- Migration: Move condition from cards table to card_instances table
-- This migration moves the condition property from being a card attribute to a card instance attribute

-- Step 1: Add condition column to card_instances table (if it exists)
-- Note: This will only work if you have a card_instances table in your database
-- The default condition for existing instances is 'near_mint'
DO $$
BEGIN
    IF EXISTS (SELECT FROM information_schema.tables WHERE table_name = 'card_instances') THEN
        ALTER TABLE card_instances 
        ADD COLUMN IF NOT EXISTS condition TEXT NOT NULL DEFAULT 'near_mint';
        
        -- Add index for faster lookups
        CREATE INDEX IF NOT EXISTS idx_card_instances_condition ON card_instances(condition);
        
        -- Add check constraint to ensure valid values
        ALTER TABLE card_instances
        ADD CONSTRAINT IF NOT EXISTS check_instance_condition 
        CHECK (condition IN ('damaged', 'played', 'lightly_played', 'excellent', 'near_mint', 'mint'));
    END IF;
END $$;

-- Step 2: Remove condition column from cards table
-- WARNING: This will drop the condition data from the cards table
-- Make sure you've migrated any important data before running this
ALTER TABLE cards 
DROP COLUMN IF EXISTS condition;

-- Step 3: Drop the old condition index and constraint from cards table if they exist
DROP INDEX IF EXISTS idx_cards_condition;

ALTER TABLE cards 
DROP CONSTRAINT IF EXISTS check_condition;

-- Note: If you need to preserve condition data, you should create a data migration script
-- that copies condition values from cards to their corresponding card_instances before
-- running this migration.
