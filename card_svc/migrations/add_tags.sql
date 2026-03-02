-- Migration: Add tags and card_tags tables for categorizing cards
-- Run this to add support for series, characters, and places tagging

-- Create tags table
CREATE TABLE IF NOT EXISTS tags (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    tag_type TEXT NOT NULL,
    description TEXT,
    UNIQUE(name, tag_type)
);

-- Create card_tags junction table (many-to-many relationship)
CREATE TABLE IF NOT EXISTS card_tags (
    card_id BIGINT NOT NULL,
    tag_id BIGINT NOT NULL,
    PRIMARY KEY (card_id, tag_id),
    FOREIGN KEY (card_id) REFERENCES cards(id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

-- Add indexes for faster lookups
CREATE INDEX IF NOT EXISTS idx_tags_type ON tags(tag_type);
CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name);
CREATE INDEX IF NOT EXISTS idx_card_tags_card_id ON card_tags(card_id);
CREATE INDEX IF NOT EXISTS idx_card_tags_tag_id ON card_tags(tag_id);

-- Add check constraint to ensure valid tag types
ALTER TABLE tags 
ADD CONSTRAINT IF NOT EXISTS check_tag_type 
CHECK (tag_type IN ('series', 'character', 'place'));

-- Example: Insert some sample tags
-- INSERT INTO tags (name, tag_type, description) VALUES
--     ('Dragon Ball', 'series', 'The legendary Dragon Ball series'),
--     ('One Piece', 'series', 'The adventures of Monkey D. Luffy'),
--     ('Goku', 'character', 'The main protagonist of Dragon Ball'),
--     ('Luffy', 'character', 'Captain of the Straw Hat Pirates'),
--     ('Namek', 'place', 'A peaceful planet in the Dragon Ball universe');
