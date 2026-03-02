-- Wishlist Service Database Schema

CREATE TABLE IF NOT EXISTS wishlist_items (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL,
    card_id BIGINT NOT NULL,
    priority VARCHAR(50) NOT NULL DEFAULT 'medium',
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT wishlist_valid_priority CHECK (priority IN ('low', 'medium', 'high')),
    CONSTRAINT wishlist_unique_user_card UNIQUE (user_id, card_id)
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_wishlist_user ON wishlist_items(user_id);
CREATE INDEX IF NOT EXISTS idx_wishlist_card ON wishlist_items(card_id);
CREATE INDEX IF NOT EXISTS idx_wishlist_priority ON wishlist_items(user_id, priority);
CREATE INDEX IF NOT EXISTS idx_wishlist_created ON wishlist_items(created_at DESC);

-- Comments
COMMENT ON TABLE wishlist_items IS 'Stores user wishlists - cards users want to acquire';
COMMENT ON COLUMN wishlist_items.priority IS 'Priority level: low, medium, or high';
COMMENT ON COLUMN wishlist_items.notes IS 'Optional user notes about why they want this card';
