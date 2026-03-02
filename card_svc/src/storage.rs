use common::{Entity, NamedEntity, SQLConnector, Storage};

use crate::Card;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CardRow {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub image_url: Option<String>,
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
                image_url TEXT\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    pub async fn find_all(&self) -> Result<Vec<Card>, String> {
        let rows = sqlx::query_as::<_, CardRow>(
            "SELECT id, name, description, rarity, image_url FROM cards ORDER BY id"
        )
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    pub async fn find_one_by_name(&self, name: &str) -> Result<Option<Card>, String> {
        let row = sqlx::query_as::<_, CardRow>(
            "SELECT id, name, description, rarity, image_url FROM cards WHERE name = $1"
        )
        .bind(name)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    pub async fn update_one(&self, card: Card) -> Result<Card, String> {
        let id = i64::from(card.id());
        let row = sqlx::query_as::<_, CardRow>(
            "UPDATE cards SET name = $2, description = $3, rarity = $4, image_url = $5 \
             WHERE id = $1 \
             RETURNING id, name, description, rarity, image_url"
        )
        .bind(id)
        .bind(card.name())
        .bind(card.description())
        .bind(card.rarity_str())
        .bind(card.image_url())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    fn from_row(row: CardRow) -> Result<Card, String> {
        let id = i32::try_from(row.id).map_err(|_| "Stored card id is invalid".to_string())?;
        Ok(Card::with_id(id, row.name, row.description, row.rarity, row.image_url))
    }
}

impl Storage<Card> for CardStorage {
    async fn save_one(&self, data: Card) -> Result<Card, String> {
        let row = sqlx::query_as::<_, CardRow>(
            "INSERT INTO cards (name, description, rarity, image_url) \
             VALUES ($1, $2, $3, $4) \
             RETURNING id, name, description, rarity, image_url"
        )
        .bind(data.name())
        .bind(data.description())
        .bind(data.rarity_str())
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
                "INSERT INTO cards (name, description, rarity, image_url) \
                 VALUES ($1, $2, $3, $4) \
                 RETURNING id, name, description, rarity, image_url",
            )
            .bind(card.name())
            .bind(card.description())
            .bind(card.rarity_str())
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
            "SELECT id, name, description, rarity, image_url FROM cards WHERE id = $1"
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
            "SELECT id, name, description, rarity, image_url FROM cards WHERE id = ANY($1)"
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
             RETURNING id, name, description, rarity, image_url"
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
             RETURNING id, name, description, rarity, image_url"
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }
}
