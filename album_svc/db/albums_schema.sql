-- Card Album System Database Schema

-- Table for storing user albums
CREATE TABLE IF NOT EXISTS albums (
    id SERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    max_slots INTEGER NOT NULL DEFAULT 20,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Table for storing cards in albums (junction table)
CREATE TABLE IF NOT EXISTS album_cards (
    id SERIAL PRIMARY KEY,
    album_id BIGINT NOT NULL REFERENCES albums(id) ON DELETE CASCADE,
    card_id INTEGER NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    slot_position INTEGER NOT NULL,
    added_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(album_id, slot_position),
    UNIQUE(album_id, card_id)
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_albums_user_id ON albums(user_id);
CREATE INDEX IF NOT EXISTS idx_albums_created_at ON albums(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_album_cards_album_id ON album_cards(album_id);
CREATE INDEX IF NOT EXISTS idx_album_cards_card_id ON album_cards(card_id);
CREATE INDEX IF NOT EXISTS idx_album_cards_slot_position ON album_cards(album_id, slot_position);

-- Function to update the updated_at timestamp
CREATE OR REPLACE FUNCTION update_album_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Trigger to automatically update updated_at
DROP TRIGGER IF EXISTS album_updated_at_trigger ON albums;
CREATE TRIGGER album_updated_at_trigger
    BEFORE UPDATE ON albums
    FOR EACH ROW
    EXECUTE FUNCTION update_album_timestamp();

-- Sample albums for demo (optional)
-- Uncomment to insert sample data
/*
INSERT INTO albums (user_id, name, description, max_slots) VALUES
    (1, 'My First Album', 'Collection of my favorite cards', 12),
    (1, 'Legendary Collection', 'Only legendary cards', 6),
    (1, 'Fire & Thunder', 'Dragons and elemental cards', 16)
ON CONFLICT DO NOTHING;
*/
