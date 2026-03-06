use common::SQLConnector;

pub async fn migrate(db: &SQLConnector) -> Result<(), String> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS albums (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            name VARCHAR(255) NOT NULL,
            description TEXT,
            max_slots INTEGER NOT NULL DEFAULT 20,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create albums table: {}", e))?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS album_cards (
            id BIGSERIAL PRIMARY KEY,
            album_id BIGINT NOT NULL REFERENCES albums(id) ON DELETE CASCADE,
            card_id INTEGER NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
            slot_position INTEGER NOT NULL,
            added_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            CONSTRAINT unique_album_slot UNIQUE(album_id, slot_position),
            CONSTRAINT unique_album_card UNIQUE(album_id, card_id)
        )"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create album_cards table: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_albums_user_id ON albums(user_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create albums user index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_albums_created_at ON albums(created_at DESC)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create albums created_at index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_album_cards_album_id ON album_cards(album_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create album_cards album index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_album_cards_card_id ON album_cards(card_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create album_cards card index: {}", e))?;

    sqlx::query(
        "CREATE OR REPLACE FUNCTION update_album_timestamp()
         RETURNS TRIGGER AS $$
         BEGIN
             NEW.updated_at = NOW();
             RETURN NEW;
         END;
         $$ LANGUAGE plpgsql"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create update_album_timestamp function: {}", e))?;

    sqlx::query("DROP TRIGGER IF EXISTS album_updated_at_trigger ON albums")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to drop album trigger: {}", e))?;

    sqlx::query(
        "CREATE TRIGGER album_updated_at_trigger
             BEFORE UPDATE ON albums
             FOR EACH ROW
             EXECUTE FUNCTION update_album_timestamp()"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create album trigger: {}", e))?;

    println!("Albums table migration completed");
    Ok(())
}
