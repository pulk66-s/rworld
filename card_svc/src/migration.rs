use common::SQLConnector;

pub async fn migrate(db: &SQLConnector) -> Result<(), String> {
    sqlx::query("ALTER TABLE cards ADD COLUMN IF NOT EXISTS description TEXT NOT NULL DEFAULT ''")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add description column: {}", e))?;

    sqlx::query("ALTER TABLE cards ADD COLUMN IF NOT EXISTS rarity TEXT NOT NULL DEFAULT 'common'")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add rarity column: {}", e))?;

    sqlx::query("ALTER TABLE cards ADD COLUMN IF NOT EXISTS image_url TEXT")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add image_url column: {}", e))?;

    println!("Cards table migration completed");
    Ok(())
}
