-- Trading Service Database Schema
-- Run this to initialize the trading_svc database

CREATE TABLE IF NOT EXISTS trades (
    id BIGSERIAL PRIMARY KEY,
    initiator_id BIGINT NOT NULL,
    recipient_id BIGINT NOT NULL,
    status VARCHAR(50) NOT NULL,
    initiator_cards BIGINT[] NOT NULL DEFAULT '{}',
    recipient_cards BIGINT[] NOT NULL DEFAULT '{}',
    initiator_approved BOOLEAN NOT NULL DEFAULT FALSE,
    recipient_approved BOOLEAN NOT NULL DEFAULT FALSE,
    last_modified_by BIGINT NOT NULL,
    message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT trades_different_users CHECK (initiator_id != recipient_id),
    CONSTRAINT trades_valid_status CHECK (status IN (
        'pending', 'counteroffered', 'approved', 'rejected', 'completed', 'cancelled'
    ))
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_trades_initiator ON trades(initiator_id);
CREATE INDEX IF NOT EXISTS idx_trades_recipient ON trades(recipient_id);
CREATE INDEX IF NOT EXISTS idx_trades_status ON trades(status);
CREATE INDEX IF NOT EXISTS idx_trades_updated_at ON trades(updated_at DESC);

-- Composite index for finding active trades between users
CREATE INDEX IF NOT EXISTS idx_trades_users_status ON trades(initiator_id, recipient_id, status);

-- Index for finding pending trades awaiting user action
CREATE INDEX IF NOT EXISTS idx_trades_pending_initiator ON trades(initiator_id, status, initiator_approved)
    WHERE status IN ('pending', 'counteroffered');
CREATE INDEX IF NOT EXISTS idx_trades_pending_recipient ON trades(recipient_id, status, recipient_approved)
    WHERE status IN ('pending', 'counteroffered');

-- Comments for documentation
COMMENT ON TABLE trades IS 'Stores trade offers between users with negotiation support';
COMMENT ON COLUMN trades.status IS 'Current state: pending, counteroffered, approved, rejected, completed, cancelled';
COMMENT ON COLUMN trades.initiator_approved IS 'Whether the initiator has approved the current trade state';
COMMENT ON COLUMN trades.recipient_approved IS 'Whether the recipient has approved the current trade state';
COMMENT ON COLUMN trades.last_modified_by IS 'User ID who last modified the trade';
