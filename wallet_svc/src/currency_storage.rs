use common::{SQLConnector, Storage};

use crate::GenericCurrency;

#[derive(Debug, Clone, sqlx::FromRow)]
struct CurrencyRow {
    id: i64,
    name: String,
    code: String,
}

#[derive(Clone)]
pub struct CurrencyStorage {
    db: SQLConnector,
}

impl CurrencyStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    pub async fn ensure_schema(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS currencies (\
                id BIGSERIAL PRIMARY KEY,\
                name TEXT NOT NULL,\
                code TEXT NOT NULL UNIQUE\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        sqlx::query("CREATE UNIQUE INDEX IF NOT EXISTS idx_currencies_code ON currencies(code)")
            .execute(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    pub async fn find_by_code(&self, code: &str) -> Result<Option<GenericCurrency>, String> {
        let row =
            sqlx::query_as::<_, CurrencyRow>("SELECT id, name, code FROM currencies WHERE code = $1")
                .bind(code)
                .fetch_optional(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

        row.map(Self::currency_from_row).transpose()
    }

    pub async fn list_all(&self) -> Result<Vec<GenericCurrency>, String> {
        let rows = sqlx::query_as::<_, CurrencyRow>(
            "SELECT id, name, code FROM currencies ORDER BY id ASC",
        )
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::currency_from_row).collect()
    }

    pub async fn update_currency(
        &self,
        id: u32,
        name: String,
        code: String,
    ) -> Result<GenericCurrency, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, CurrencyRow>(
            "UPDATE currencies\
             SET name = $2, code = $3\
             WHERE id = $1\
             RETURNING id, name, code",
        )
        .bind(id)
        .bind(name)
        .bind(code)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::currency_from_row(row)
    }

    fn currency_from_row(row: CurrencyRow) -> Result<GenericCurrency, String> {
        let id = u32::try_from(row.id).map_err(|_| "Stored currency id is invalid".to_string())?;
        Ok(GenericCurrency::with_id(id, row.name, row.code))
    }
}

impl Storage<GenericCurrency> for CurrencyStorage {
    async fn delete(&self, id: u32) -> Result<GenericCurrency, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, CurrencyRow>(
            "DELETE FROM currencies WHERE id = $1 RETURNING id, name, code",
        )
        .bind(id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::currency_from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<GenericCurrency>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, CurrencyRow>(
            "DELETE FROM currencies WHERE id = ANY($1) RETURNING id, name, code",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::currency_from_row).collect()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<GenericCurrency>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, CurrencyRow>(
            "SELECT id, name, code FROM currencies WHERE id = ANY($1)",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::currency_from_row).collect()
    }

    async fn find_one(&self, id: u32) -> Result<Option<GenericCurrency>, String> {
        let id = i64::from(id);
        let row =
            sqlx::query_as::<_, CurrencyRow>("SELECT id, name, code FROM currencies WHERE id = $1")
                .bind(id)
                .fetch_optional(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

        row.map(Self::currency_from_row).transpose()
    }

    async fn save_many(&self, data: Vec<GenericCurrency>) -> Result<Vec<GenericCurrency>, String> {
        let mut results = Vec::with_capacity(data.len());
        for currency in data {
            let row = sqlx::query_as::<_, CurrencyRow>(
                "INSERT INTO currencies (name, code) VALUES ($1, $2) RETURNING id, name, code",
            )
            .bind(currency.name())
            .bind(currency.code())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

            results.push(Self::currency_from_row(row)?);
        }

        Ok(results)
    }

    async fn save_one(&self, data: GenericCurrency) -> Result<GenericCurrency, String> {
        let row = sqlx::query_as::<_, CurrencyRow>(
            "INSERT INTO currencies (name, code) VALUES ($1, $2) RETURNING id, name, code",
        )
        .bind(data.name())
        .bind(data.code())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::currency_from_row(row)
    }
}
