use common::{NamedEntity, SQLConnector, Storage};

use crate::Item;

#[derive(Debug, Clone, sqlx::FromRow)]
struct ItemRow {
    id: i64,
    name: String,
}

pub struct ItemStorage {
    db: SQLConnector,
}

impl ItemStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    fn from_row(row: ItemRow) -> Result<Item, String> {
        let id = u32::try_from(row.id).map_err(|_| "Stored item id is invalid".to_string())?;
        Ok(Item::with_id(id, row.name))
    }
}

impl Storage<Item> for ItemStorage {
    async fn delete(&self, id: u32) -> Result<Item, String> {
        let id = i64::from(id);
        let row =
            sqlx::query_as::<_, ItemRow>("DELETE FROM items WHERE id = $1 RETURNING id, name")
                .bind(id)
                .fetch_one(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Item>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows =
            sqlx::query_as::<_, ItemRow>("DELETE FROM items WHERE id = ANY($1) RETURNING id, name")
                .bind(&ids)
                .fetch_all(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Item>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, ItemRow>("SELECT id, name FROM items WHERE id = ANY($1)")
            .bind(&ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_one(&self, id: u32) -> Result<Option<Item>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, ItemRow>("SELECT id, name FROM items WHERE id = $1")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn save_many(&self, data: Vec<Item>) -> Result<Vec<Item>, String> {
        let mut results = Vec::with_capacity(data.len());
        for item in data {
            let row = sqlx::query_as::<_, ItemRow>(
                "INSERT INTO items (name) VALUES ($1) RETURNING id, name",
            )
            .bind(item.name())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

            results.push(Self::from_row(row)?);
        }

        Ok(results)
    }

    async fn save_one(&self, data: Item) -> Result<Item, String> {
        let row =
            sqlx::query_as::<_, ItemRow>("INSERT INTO items (name) VALUES ($1) RETURNING id, name")
                .bind(data.name())
                .fetch_one(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}
