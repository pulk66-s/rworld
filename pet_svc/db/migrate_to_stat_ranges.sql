-- Migration script to convert from single stat values to stat ranges
-- This script updates the pets table to use stat ranges instead of single values

-- Step 1: Add new columns for stat ranges
ALTER TABLE pets 
    ADD COLUMN IF NOT EXISTS hp_min INTEGER,
    ADD COLUMN IF NOT EXISTS hp_max INTEGER,
    ADD COLUMN IF NOT EXISTS attack_min INTEGER,
    ADD COLUMN IF NOT EXISTS attack_max INTEGER,
    ADD COLUMN IF NOT EXISTS defense_min INTEGER,
    ADD COLUMN IF NOT EXISTS defense_max INTEGER,
    ADD COLUMN IF NOT EXISTS speed_min INTEGER,
    ADD COLUMN IF NOT EXISTS speed_max INTEGER;

-- Step 2: Copy existing base_* values to new range columns (min = max = old value)
UPDATE pets 
SET 
    hp_min = base_hp,
    hp_max = base_hp,
    attack_min = base_attack,
    attack_max = base_attack,
    defense_min = base_defense,
    defense_max = base_defense,
    speed_min = base_speed,
    speed_max = base_speed
WHERE hp_min IS NULL;

-- Step 3: Make new columns NOT NULL
ALTER TABLE pets 
    ALTER COLUMN hp_min SET NOT NULL,
    ALTER COLUMN hp_max SET NOT NULL,
    ALTER COLUMN attack_min SET NOT NULL,
    ALTER COLUMN attack_max SET NOT NULL,
    ALTER COLUMN defense_min SET NOT NULL,
    ALTER COLUMN defense_max SET NOT NULL,
    ALTER COLUMN speed_min SET NOT NULL,
    ALTER COLUMN speed_max SET NOT NULL;

-- Step 4: Add constraints
ALTER TABLE pets 
    ADD CONSTRAINT check_hp_range CHECK (hp_max >= hp_min),
    ADD CONSTRAINT check_attack_range CHECK (attack_max >= attack_min),
    ADD CONSTRAINT check_defense_range CHECK (defense_max >= defense_min),
    ADD CONSTRAINT check_speed_range CHECK (speed_max >= speed_min),
    ADD CONSTRAINT check_hp_min_positive CHECK (hp_min > 0),
    ADD CONSTRAINT check_attack_min_positive CHECK (attack_min > 0),
    ADD CONSTRAINT check_defense_min_positive CHECK (defense_min > 0),
    ADD CONSTRAINT check_speed_min_positive CHECK (speed_min > 0);

-- Step 5: Drop old columns
ALTER TABLE pets 
    DROP COLUMN IF EXISTS base_hp,
    DROP COLUMN IF EXISTS base_attack,
    DROP COLUMN IF EXISTS base_defense,
    DROP COLUMN IF EXISTS base_speed;

-- Step 6: Add rolled stat columns to pet_instances
ALTER TABLE pet_instances
    ADD COLUMN IF NOT EXISTS rolled_hp INTEGER,
    ADD COLUMN IF NOT EXISTS rolled_attack INTEGER,
    ADD COLUMN IF NOT EXISTS rolled_defense INTEGER,
    ADD COLUMN IF NOT EXISTS rolled_speed INTEGER;

-- Step 7: Add constraints for rolled stats
ALTER TABLE pet_instances 
    ADD CONSTRAINT IF NOT EXISTS check_egg_no_rolled_stats 
        CHECK (is_hatched = TRUE OR (rolled_hp IS NULL AND rolled_attack IS NULL AND rolled_defense IS NULL AND rolled_speed IS NULL)),
    ADD CONSTRAINT IF NOT EXISTS check_hatched_has_rolled_stats 
        CHECK (is_hatched = FALSE OR (rolled_hp IS NOT NULL AND rolled_attack IS NOT NULL AND rolled_defense IS NOT NULL AND rolled_speed IS NOT NULL));

-- Note: For existing hatched pet instances, you'll need to manually roll their stats
-- Here's a sample query to update existing hatched pets with rolled stats:
-- UPDATE pet_instances pi
-- SET 
--     rolled_hp = (SELECT hp_min + floor(random() * (hp_max - hp_min + 1)) FROM pets WHERE id = pi.pet_id),
--     rolled_attack = (SELECT attack_min + floor(random() * (attack_max - attack_min + 1)) FROM pets WHERE id = pi.pet_id),
--     rolled_defense = (SELECT defense_min + floor(random() * (defense_max - defense_min + 1)) FROM pets WHERE id = pi.pet_id),
--     rolled_speed = (SELECT speed_min + floor(random() * (speed_max - speed_min + 1)) FROM pets WHERE id = pi.pet_id)
-- WHERE is_hatched = TRUE AND rolled_hp IS NULL;
