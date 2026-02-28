use common::{NamedEntity, SQLConnector, Storage};

use crate::Card;

#[derive(Debug, Clone, sqlx::FromRow)]
struct CardRow {
    id: i64,
    name: String,
    description: String,
    rarity: String,
    condition: String,
    image_url: Option<String>,
}

#[derive(Clone)]
pub struct CardStorage {
    db: SQLConnector,
}

impl CardStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    pub async fn ensure_schema(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS cards (\
                id BIGSERIAL PRIMARY KEY,\
                name TEXT NOT NULL,\
                description TEXT NOT NULL DEFAULT '',\
                rarity TEXT NOT NULL DEFAULT 'common',\
                condition TEXT NOT NULL DEFAULT 'near_mint',\
                image_url TEXT\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    fn from_row(row: CardRow) -> Result<Card, String> {
        let id = i32::try_from(row.id).map_err(|_| "Stored card id is invalid".to_string())?;
        Ok(Card::with_id(id, row.name, row.description, row.rarity, row.condition, row.image_url))
    }
}

impl Storage<Card> for CardStorage {
    async fn save_one(&self, data: Card) -> Result<Card, String> {
        let row = sqlx::query_as::<_, CardRow>(
            "INSERT INTO cards (name, description, rarity, condition, image_url) \
             VALUES ($1, $2, $3, $4, $5) \
             RETURNING id, name, description, rarity, condition, image_url"
        )
        .bind(data.name())
        .bind(data.description())
        .bind(data.rarity_str())
        .bind(data.condition_str())
        .bind(data.image_url())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn save_many(&self, data: Vec<Card>) -> Result<Vec<Card>, String> {
        let mut results = Vec::with_capacity(data.len());
        for card in data {
            let row = sqlx::query_as::<_, CardRow>(
                "INSERT INTO cards (name, description, rarity, condition, image_url) \
                 VALUES ($1, $2, $3, $4, $5) \
                 RETURNING id, name, description, rarity, condition, image_url",
            )
            .bind(card.name())
            .bind(card.description())
            .bind(card.rarity_str())
            .bind(card.condition_str())
            .bind(card.image_url())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

            results.push(Self::from_row(row)?);
        }

        Ok(results)
    }

    async fn find_one(&self, id: u32) -> Result<Option<Card>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, CardRow>(
            "SELECT id, name, description, rarity, condition, image_url FROM cards WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Card>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, CardRow>(
            "SELECT id, name, description, rarity, condition, image_url FROM cards WHERE id = ANY($1)"
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn delete(&self, id: u32) -> Result<Card, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, CardRow>(
            "DELETE FROM cards WHERE id = $1 \
             RETURNING id, name, description, rarity, condition, image_url"
        )
        .bind(id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Card>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, CardRow>(
            "DELETE FROM cards WHERE id = ANY($1) \
             RETURNING id, name, description, rarity, condition, image_url"
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }
}
