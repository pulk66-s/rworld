use sqlx::PgPool;

pub async fn migrate(pool: &PgPool) -> Result<(), String> {
    let schema = include_str!("../db/init.sql");
    sqlx::raw_sql(schema)
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to initialize fight schema: {}", e))?;
    
    Ok(())
}
