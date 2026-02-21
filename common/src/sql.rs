use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SQLError {
    #[error("connection failed: {0}")]
    ConnectionFailed(#[from] sqlx::Error),

    #[error("query failed: {0}")]
    QueryFailed(String),

    #[error("not connected")]
    NotConnected,
}

#[derive(Clone)]
pub struct SQLConnector {
    pool: PgPool,
}

impl SQLConnector {
    pub async fn connect(url: &str) -> Result<Self, SQLError> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(url)
            .await?;

        Ok(Self { pool })
    }

    pub async fn connect_with_pool_size(
        url: &str,
        max_connections: u32,
    ) -> Result<Self, SQLError> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(url)
            .await?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn execute(&self, query: &str) -> Result<u64, SQLError> {
        let result = sqlx::query(query).execute(&self.pool).await?;
        Ok(result.rows_affected())
    }

    pub async fn fetch_all(
        &self,
        query: &str,
    ) -> Result<Vec<sqlx::postgres::PgRow>, SQLError> {
        let rows = sqlx::query(query).fetch_all(&self.pool).await?;
        Ok(rows)
    }

    pub async fn fetch_optional(
        &self,
        query: &str,
    ) -> Result<Option<sqlx::postgres::PgRow>, SQLError> {
        let row = sqlx::query(query).fetch_optional(&self.pool).await?;
        Ok(row)
    }

    pub async fn ping(&self) -> Result<(), SQLError> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .map(|_| ())
            .map_err(SQLError::from)
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }
}