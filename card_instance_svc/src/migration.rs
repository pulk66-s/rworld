use common::SQLConnector;

pub async fn migrate(db: &SQLConnector) -> Result<(), String> {
    sqlx::query("ALTER TABLE card_instances ADD COLUMN IF NOT EXISTS condition TEXT NOT NULL DEFAULT 'near_mint'")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to add condition column: {}", e))?;

    let _ = sqlx::query(
        "ALTER TABLE card_instances ADD CONSTRAINT check_instance_condition 
         CHECK (condition IN ('damaged', 'played', 'lightly_played', 'excellent', 'near_mint', 'mint'))"
    )
    .execute(db.pool())
    .await;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_card_instances_condition ON card_instances(condition)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create condition index: {}", e))?;

    println!("Card instances table migration completed");
    Ok(())
}
