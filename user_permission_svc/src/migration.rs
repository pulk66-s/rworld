use common::SQLConnector;

pub async fn migrate(db: &SQLConnector) -> Result<(), String> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS permissions (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL,
            service VARCHAR(50) NOT NULL,
            action VARCHAR(50) NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            CONSTRAINT fk_permissions_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
            CONSTRAINT unique_permission UNIQUE (user_id, service, action)
        )"
    )
    .execute(db.pool())
    .await
    .map_err(|e| format!("Failed to create permissions table: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_permissions_user ON permissions(user_id)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create permissions user index: {}", e))?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_permissions_service ON permissions(service)")
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to create permissions service index: {}", e))?;

    println!("Permissions table migration completed");
    Ok(())
}
