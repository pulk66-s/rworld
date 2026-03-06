-- Pet Instance System Database Schema

-- Table for storing pet instances (eggs and hatched pets owned by users)
CREATE TABLE IF NOT EXISTS pet_instances (
    id BIGSERIAL PRIMARY KEY,
    pet_id BIGINT NOT NULL,
    owner_id BIGINT NOT NULL,
    is_hatched BOOLEAN NOT NULL DEFAULT FALSE,
    level INTEGER CHECK (level IS NULL OR level > 0),
    -- Base rolled stats (rolled once when hatched, permanent)
    rolled_hp INTEGER CHECK (rolled_hp IS NULL OR rolled_hp > 0),
    rolled_attack INTEGER CHECK (rolled_attack IS NULL OR rolled_attack > 0),
    rolled_defense INTEGER CHECK (rolled_defense IS NULL OR rolled_defense > 0),
    rolled_speed INTEGER CHECK (rolled_speed IS NULL OR rolled_speed > 0),
    obtained_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    hatched_at TIMESTAMP WITH TIME ZONE,
    CONSTRAINT fk_pet_instances_pet FOREIGN KEY (pet_id) REFERENCES pets (id) ON DELETE RESTRICT,
    CONSTRAINT fk_pet_instances_owner FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT check_egg_no_level CHECK (is_hatched = TRUE OR level IS NULL),
    CONSTRAINT check_hatched_has_level CHECK (is_hatched = FALSE OR level IS NOT NULL),
    CONSTRAINT check_egg_no_rolled_stats CHECK (is_hatched = TRUE OR (rolled_hp IS NULL AND rolled_attack IS NULL AND rolled_defense IS NULL AND rolled_speed IS NULL)),
    CONSTRAINT check_hatched_has_rolled_stats CHECK (is_hatched = FALSE OR (rolled_hp IS NOT NULL AND rolled_attack IS NOT NULL AND rolled_defense IS NOT NULL AND rolled_speed IS NOT NULL))
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_pet_instances_pet_id ON pet_instances(pet_id);
CREATE INDEX IF NOT EXISTS idx_pet_instances_owner_id ON pet_instances(owner_id);
CREATE INDEX IF NOT EXISTS idx_pet_instances_is_hatched ON pet_instances(is_hatched);

-- Optional: Add a trigger to automatically set hatched_at timestamp
CREATE OR REPLACE FUNCTION set_hatched_at()
RETURNS TRIGGER AS $$
BEGIN
    IF NEW.is_hatched = TRUE AND OLD.is_hatched = FALSE THEN
        NEW.hatched_at = NOW();
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_set_hatched_at
    BEFORE UPDATE ON pet_instances
    FOR EACH ROW
    EXECUTE FUNCTION set_hatched_at();
