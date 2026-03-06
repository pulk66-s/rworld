-- Wallet Service Database Schema

-- Create custom types
CREATE TYPE transaction_type AS ENUM ('add', 'deduct', 'transfer');

-- Coins table - stores coin type definitions (dynamic)
CREATE TABLE IF NOT EXISTS coins (
    coin_id BIGSERIAL PRIMARY KEY,
    code VARCHAR(50) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    icon_url TEXT,
    is_active BOOLEAN NOT NULL DEFAULT true,
    display_order INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Wallets table - stores user balances for each coin type
CREATE TABLE IF NOT EXISTS wallets (
    wallet_id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL,
    coin_id BIGINT NOT NULL REFERENCES coins(coin_id),
    balance BIGINT NOT NULL DEFAULT 0 CHECK (balance >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, coin_id)
);

-- Transactions table - stores transaction history
CREATE TABLE IF NOT EXISTS transactions (
    transaction_id BIGSERIAL PRIMARY KEY,
    wallet_id BIGINT NOT NULL REFERENCES wallets(wallet_id),
    user_id BIGINT NOT NULL,
    coin_id BIGINT NOT NULL REFERENCES coins(coin_id),
    transaction_type transaction_type NOT NULL,
    amount BIGINT NOT NULL CHECK (amount > 0),
    balance_before BIGINT NOT NULL,
    balance_after BIGINT NOT NULL,
    recipient_user_id BIGINT,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_coins_code ON coins(code);
CREATE INDEX IF NOT EXISTS idx_coins_is_active ON coins(is_active);
CREATE INDEX IF NOT EXISTS idx_wallets_user_id ON wallets(user_id);
CREATE INDEX IF NOT EXISTS idx_wallets_coin_id ON wallets(coin_id);
CREATE INDEX IF NOT EXISTS idx_transactions_wallet_id ON transactions(wallet_id);
CREATE INDEX IF NOT EXISTS idx_transactions_user_id ON transactions(user_id);
CREATE INDEX IF NOT EXISTS idx_transactions_coin_id ON transactions(coin_id);
CREATE INDEX IF NOT EXISTS idx_transactions_created_at ON transactions(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_transactions_recipient ON transactions(recipient_user_id) WHERE recipient_user_id IS NOT NULL;

-- Function to update updated_at timestamp for coins
CREATE OR REPLACE FUNCTION update_coin_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Function to update updated_at timestamp for wallets
CREATE OR REPLACE FUNCTION update_wallet_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Trigger to automatically update updated_at on coins
CREATE TRIGGER coin_updated_at
    BEFORE UPDATE ON coins
    FOR EACH ROW
    EXECUTE FUNCTION update_coin_timestamp();

-- Trigger to automatically update updated_at on wallets
CREATE TRIGGER wallet_updated_at
    BEFORE UPDATE ON wallets
    FOR EACH ROW
    EXECUTE FUNCTION update_wallet_timestamp();

-- Insert default coin types (optional - for convenience)
INSERT INTO coins (code, name, description, display_order) VALUES
    ('gold', 'Gold', 'Primary currency for trading and purchases', 0),
    ('silver', 'Silver', 'Secondary currency for common items', 1),
    ('gems', 'Gems', 'Premium currency for special items', 2),
    ('crystals', 'Crystals', 'Rare currency for exclusive content', 3),
    ('tokens', 'Tokens', 'Event currency for limited-time rewards', 4)
ON CONFLICT (code) DO NOTHING;
