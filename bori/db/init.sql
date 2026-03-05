CREATE TABLE
    IF NOT EXISTS users (
        id BIGSERIAL PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT NOT NULL UNIQUE,
        hashed_password TEXT NOT NULL
    );

CREATE TABLE
    IF NOT EXISTS cards (
        id BIGSERIAL PRIMARY KEY,
        name TEXT NOT NULL,
        description TEXT NOT NULL DEFAULT '',
        rarity TEXT NOT NULL DEFAULT 'common',
        image_url TEXT,
        CONSTRAINT check_card_rarity CHECK (rarity IN ('common', 'uncommon', 'rare', 'epic', 'legendary'))
    );

CREATE TABLE
    IF NOT EXISTS card_instances (
        id BIGSERIAL PRIMARY KEY,
        card_id BIGINT NOT NULL,
        owner_id BIGINT NOT NULL,
        condition TEXT NOT NULL DEFAULT 'near_mint',
        CONSTRAINT fk_card_instances_card FOREIGN KEY (card_id) REFERENCES cards (id) ON DELETE RESTRICT,
        CONSTRAINT fk_card_instances_owner FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
        CONSTRAINT check_instance_condition CHECK (condition IN ('damaged', 'played', 'lightly_played', 'excellent', 'near_mint', 'mint'))
    );

CREATE INDEX IF NOT EXISTS idx_card_instances_condition ON card_instances(condition);

CREATE TABLE
    IF NOT EXISTS card_inventories (
        inventory_id BIGINT NOT NULL,
        item_id BIGINT NOT NULL,
        quantity INTEGER NOT NULL CHECK (quantity >= 0),
        CONSTRAINT fk_card_inventories_item FOREIGN KEY (item_id) REFERENCES card_instances (id) ON DELETE CASCADE,
        PRIMARY KEY (inventory_id, item_id)
    );

-- Auction System Tables

-- Create auctions table
CREATE TABLE IF NOT EXISTS auctions (
    id BIGSERIAL PRIMARY KEY,
    card_instance_id BIGINT NOT NULL,
    seller_id BIGINT NOT NULL,
    starting_price BIGINT NOT NULL CHECK (starting_price > 0),
    current_price BIGINT NOT NULL CHECK (current_price >= starting_price),
    buyout_price BIGINT CHECK (buyout_price IS NULL OR buyout_price > starting_price),
    min_bid_increment BIGINT NOT NULL DEFAULT 100 CHECK (min_bid_increment > 0),
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'completed', 'cancelled', 'expired')),
    start_time TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    end_time TIMESTAMP WITH TIME ZONE NOT NULL,
    winner_id BIGINT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    CONSTRAINT valid_times CHECK (end_time > start_time),
    CONSTRAINT valid_buyout CHECK (buyout_price IS NULL OR buyout_price > current_price OR status != 'active'),
    CONSTRAINT fk_auctions_card FOREIGN KEY (card_instance_id) REFERENCES card_instances (id) ON DELETE CASCADE,
    CONSTRAINT fk_auctions_seller FOREIGN KEY (seller_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_auctions_winner FOREIGN KEY (winner_id) REFERENCES users (id) ON DELETE SET NULL
);

-- Create bids table
CREATE TABLE IF NOT EXISTS bids (
    id BIGSERIAL PRIMARY KEY,
    auction_id BIGINT NOT NULL,
    bidder_id BIGINT NOT NULL,
    amount BIGINT NOT NULL CHECK (amount > 0),
    bid_time TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_winner BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    CONSTRAINT fk_bids_auction FOREIGN KEY (auction_id) REFERENCES auctions (id) ON DELETE CASCADE,
    CONSTRAINT fk_bids_bidder FOREIGN KEY (bidder_id) REFERENCES users (id) ON DELETE CASCADE
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_auctions_status ON auctions(status);
CREATE INDEX IF NOT EXISTS idx_auctions_seller ON auctions(seller_id);
CREATE INDEX IF NOT EXISTS idx_auctions_end_time ON auctions(end_time) WHERE status = 'active';
CREATE INDEX IF NOT EXISTS idx_auctions_card_instance ON auctions(card_instance_id);
CREATE INDEX IF NOT EXISTS idx_bids_auction ON bids(auction_id, bid_time DESC);
CREATE INDEX IF NOT EXISTS idx_bids_bidder ON bids(bidder_id);
CREATE INDEX IF NOT EXISTS idx_bids_winner ON bids(auction_id, is_winner) WHERE is_winner = TRUE;

-- Trigger to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_auctions_updated_at BEFORE UPDATE ON auctions
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- User Permission System Tables

CREATE TABLE IF NOT EXISTS permissions (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL,
    service VARCHAR(50) NOT NULL,
    action VARCHAR(50) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    CONSTRAINT fk_permissions_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT unique_permission UNIQUE (user_id, service, action)
);

CREATE INDEX IF NOT EXISTS idx_permissions_user ON permissions(user_id);
CREATE INDEX IF NOT EXISTS idx_permissions_service ON permissions(service);

-- Trading System Tables

CREATE TABLE IF NOT EXISTS trades (
    id BIGSERIAL PRIMARY KEY,
    proposer_id BIGINT NOT NULL,
    receiver_id BIGINT NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected', 'cancelled', 'executed', 'counter_offered')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    CONSTRAINT fk_trades_proposer FOREIGN KEY (proposer_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_trades_receiver FOREIGN KEY (receiver_id) REFERENCES users (id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS trade_items (
    id BIGSERIAL PRIMARY KEY,
    trade_id BIGINT NOT NULL,
    card_instance_id BIGINT NOT NULL,
    owner_type VARCHAR(20) NOT NULL CHECK (owner_type IN ('proposer', 'receiver')),
    CONSTRAINT fk_trade_items_trade FOREIGN KEY (trade_id) REFERENCES trades (id) ON DELETE CASCADE,
    CONSTRAINT fk_trade_items_card FOREIGN KEY (card_instance_id) REFERENCES card_instances (id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_trades_proposer ON trades(proposer_id);
CREATE INDEX IF NOT EXISTS idx_trades_receiver ON trades(receiver_id);
CREATE INDEX IF NOT EXISTS idx_trades_status ON trades(status);
CREATE INDEX IF NOT EXISTS idx_trade_items_trade ON trade_items(trade_id);

-- Wishlist System Tables

CREATE TABLE IF NOT EXISTS wishlist_items (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL,
    card_id BIGINT NOT NULL,
    priority INTEGER DEFAULT 3 CHECK (priority >= 1 AND priority <= 5),
    notes TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    CONSTRAINT fk_wishlist_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_wishlist_card FOREIGN KEY (card_id) REFERENCES cards (id) ON DELETE CASCADE,
    CONSTRAINT unique_wishlist_item UNIQUE (user_id, card_id)
);

CREATE INDEX IF NOT EXISTS idx_wishlist_user ON wishlist_items(user_id);
CREATE INDEX IF NOT EXISTS idx_wishlist_card ON wishlist_items(card_id);
CREATE INDEX IF NOT EXISTS idx_wishlist_priority ON wishlist_items(user_id, priority);

CREATE TRIGGER update_trades_updated_at BEFORE UPDATE ON trades
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_wishlist_updated_at BEFORE UPDATE ON wishlist_items
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();