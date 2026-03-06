use sqlx::PgPool;

pub async fn migrate(pool: &PgPool) -> Result<(), String> {
    // Create transaction_type enum if it doesn't exist
    // Note: CREATE TYPE doesn't support IF NOT EXISTS, so we check manually
    let type_exists: (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM pg_type WHERE typname = 'transaction_type')"
    )
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Failed to check if transaction_type exists: {}", e))?;
    
    if !type_exists.0 {
        sqlx::query("CREATE TYPE transaction_type AS ENUM ('add', 'deduct', 'transfer')")
            .execute(pool)
            .await
            .map_err(|e| format!("Failed to create transaction_type enum: {}", e))?;
    }

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS coins (
            coin_id BIGSERIAL PRIMARY KEY,
            code VARCHAR(50) NOT NULL UNIQUE,
            name VARCHAR(100) NOT NULL,
            description TEXT,
            icon_url TEXT,
            is_active BOOLEAN NOT NULL DEFAULT true,
            display_order INT NOT NULL DEFAULT 0,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create coins table: {}", e))?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS wallets (
            wallet_id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL,
            coin_id BIGINT NOT NULL REFERENCES coins(coin_id),
            balance BIGINT NOT NULL DEFAULT 0 CHECK (balance >= 0),
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE(user_id, coin_id)
        )"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create wallets table: {}", e))?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS transactions (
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
        )"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create transactions table: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_coins_code ON coins(code)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create coins code index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_coins_is_active ON coins(is_active)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create coins is_active index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_wallets_user_id ON wallets(user_id)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create wallets user index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_wallets_coin_id ON wallets(coin_id)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create wallets coin index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_transactions_wallet_id ON transactions(wallet_id)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create transactions wallet index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_transactions_user_id ON transactions(user_id)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create transactions user index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_transactions_coin_id ON transactions(coin_id)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create transactions coin index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_transactions_created_at ON transactions(created_at DESC)")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create transactions created_at index: {}", e))?;

    sqlx::query(
        "CREATE OR REPLACE FUNCTION update_coin_timestamp()
         RETURNS TRIGGER AS $$
         BEGIN
             NEW.updated_at = NOW();
             RETURN NEW;
         END;
         $$ LANGUAGE plpgsql"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create update_coin_timestamp function: {}", e))?;

    sqlx::query(
        "CREATE OR REPLACE FUNCTION update_wallet_timestamp()
         RETURNS TRIGGER AS $$
         BEGIN
             NEW.updated_at = NOW();
             RETURN NEW;
         END;
         $$ LANGUAGE plpgsql"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create update_wallet_timestamp function: {}", e))?;

    sqlx::query("DROP TRIGGER IF EXISTS coin_updated_at ON coins")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to drop coin trigger: {}", e))?;

    sqlx::query(
        "CREATE TRIGGER coin_updated_at
         BEFORE UPDATE ON coins
         FOR EACH ROW
         EXECUTE FUNCTION update_coin_timestamp()"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create coin trigger: {}", e))?;

    sqlx::query("DROP TRIGGER IF EXISTS wallet_updated_at ON wallets")
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to drop wallet trigger: {}", e))?;

    sqlx::query(
        "CREATE TRIGGER wallet_updated_at
         BEFORE UPDATE ON wallets
         FOR EACH ROW
         EXECUTE FUNCTION update_wallet_timestamp()"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create wallet trigger: {}", e))?;

    sqlx::query(
        "INSERT INTO coins (code, name, description, display_order) VALUES
         ('gold', 'Gold', 'Primary currency for trading and purchases', 0),
         ('silver', 'Silver', 'Secondary currency for common items', 1),
         ('gems', 'Gems', 'Premium currency for special items', 2),
         ('crystals', 'Crystals', 'Rare currency for exclusive content', 3),
         ('tokens', 'Tokens', 'Event currency for limited-time rewards', 4)
         ON CONFLICT (code) DO NOTHING"
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to insert default coins: {}", e))?;

    println!("Wallet tables migration completed");
    Ok(())
}
