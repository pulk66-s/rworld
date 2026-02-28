-- Daily Card Drop Service Database Schema

-- Table for storing all available cards
CREATE TABLE IF NOT EXISTS cards (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT NOT NULL,
    rarity VARCHAR(50) NOT NULL CHECK (rarity IN ('common', 'uncommon', 'rare', 'epic', 'legendary')),
    image_url TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Table for user subscriptions (to determine premium status)
CREATE TABLE IF NOT EXISTS user_subscriptions (
    id SERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status VARCHAR(50) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'cancelled', 'expired')),
    started_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id)
);

-- Table for storing daily drops
CREATE TABLE IF NOT EXISTS daily_drops (
    id SERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    drop_date TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    card_ids INTEGER[] NOT NULL,
    chosen_card_id INTEGER REFERENCES cards(id),
    claimed BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Table for storing user's card collection
CREATE TABLE IF NOT EXISTS user_cards (
    id SERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    card_id INTEGER NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL DEFAULT 1,
    acquired_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id, card_id)
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_daily_drops_user_date ON daily_drops(user_id, drop_date DESC);
CREATE INDEX IF NOT EXISTS idx_daily_drops_claimed ON daily_drops(claimed);
CREATE INDEX IF NOT EXISTS idx_user_cards_user_id ON user_cards(user_id);
CREATE INDEX IF NOT EXISTS idx_user_subscriptions_user_id ON user_subscriptions(user_id);
CREATE INDEX IF NOT EXISTS idx_user_subscriptions_status ON user_subscriptions(status, expires_at);

-- Insert some sample cards
INSERT INTO cards (name, description, rarity, image_url) VALUES
    ('Fire Dragon', 'A powerful dragon that breathes fire', 'legendary', NULL),
    ('Ice Wizard', 'Master of ice magic', 'epic', NULL),
    ('Forest Ranger', 'Expert archer from the deep woods', 'rare', NULL),
    ('Storm Knight', 'Wielder of lightning powers', 'rare', NULL),
    ('Shadow Assassin', 'Strikes from the darkness', 'epic', NULL),
    ('Healing Priest', 'Restores health to allies', 'uncommon', NULL),
    ('Stone Golem', 'Nearly indestructible defender', 'uncommon', NULL),
    ('Swift Scout', 'Fast and agile warrior', 'common', NULL),
    ('Battle Mage', 'Combines magic and melee combat', 'rare', NULL),
    ('Phoenix Guardian', 'Reborn from the ashes', 'legendary', NULL),
    ('Earth Shaman', 'Commands the power of nature', 'epic', NULL),
    ('Frost Giant', 'Massive warrior from frozen lands', 'rare', NULL),
    ('Light Paladin', 'Holy warrior of justice', 'uncommon', NULL),
    ('Dark Sorcerer', 'Master of forbidden magic', 'epic', NULL),
    ('Wind Dancer', 'Graceful and elusive fighter', 'uncommon', NULL),
    ('Iron Warrior', 'Heavily armored soldier', 'common', NULL),
    ('Mystic Oracle', 'Sees the future', 'rare', NULL),
    ('Thunder Dragon', 'Electric dragon of the skies', 'legendary', NULL),
    ('Poison Alchemist', 'Expert in toxic concoctions', 'uncommon', NULL),
    ('Crystal Mage', 'Manipulates crystalline energy', 'rare', NULL),
    ('Brave Knight', 'Courageous defender of the realm', 'common', NULL),
    ('Wild Berserker', 'Fights with uncontrolled rage', 'uncommon', NULL),
    ('Moon Archer', 'Shoots arrows blessed by moonlight', 'rare', NULL),
    ('Flame Elementalist', 'Controls fire at will', 'epic', NULL),
    ('Steel Guardian', 'Protects with unwavering loyalty', 'common', NULL)
ON CONFLICT DO NOTHING;
