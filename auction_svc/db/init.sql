-- Auction Service Database Schema

-- Auction statuses
-- 'active': auction is ongoing and accepting bids
-- 'completed': auction ended successfully with a winner
-- 'cancelled': auction was cancelled by seller
-- 'expired': auction ended without any bids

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
    CONSTRAINT valid_buyout CHECK (buyout_price IS NULL OR buyout_price > current_price OR status != 'active')
);

-- Create bids table
CREATE TABLE IF NOT EXISTS bids (
    id BIGSERIAL PRIMARY KEY,
    auction_id BIGINT NOT NULL REFERENCES auctions(id) ON DELETE CASCADE,
    bidder_id BIGINT NOT NULL,
    amount BIGINT NOT NULL CHECK (amount > 0),
    bid_time TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_winner BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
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
