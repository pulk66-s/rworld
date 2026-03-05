use crate::CardInstance;
use card::{Card, CardCondition};
use common::{SQLConnector, Storage};
use user::User;

#[derive(Clone)]
pub struct CardInstanceStorage {
    db: SQLConnector,
}

#[derive(sqlx::FromRow)]
struct CardInstanceRow {
    id: i64,
    card_id: i64,
    owner_id: i64,
    condition: String,
    // Card fields
    card_name: String,
    card_description: String,
    card_rarity: String,
    card_image_url: Option<String>,
    // User fields
    owner_name: String,
    owner_email: String,
    owner_hashed_password: String,
}

impl CardInstanceStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    fn from_row(row: CardInstanceRow) -> Result<CardInstance, String> {
        let condition = CardCondition::from_str(&row.condition)?;
        
        let card = Card::with_id(
            row.card_id as i32,
            row.card_name,
            row.card_description,
            row.card_rarity,
            row.card_image_url,
        );

        let owner = User {
            id: row.owner_id,
            name: row.owner_name,
            email: row.owner_email,
            hashed_password: row.owner_hashed_password,
        };

        Ok(CardInstance::with_id(row.id as u32, card, owner, condition))
    }

    pub async fn find_by_owner(&self, owner_id: i64) -> Result<Vec<CardInstance>, String> {
        let rows = sqlx::query_as::<_, CardInstanceRow>(
            "SELECT ci.id, ci.card_id, ci.owner_id, ci.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM card_instances ci \
             JOIN cards c ON c.id = ci.card_id \
             JOIN users u ON u.id = ci.owner_id \
             WHERE ci.owner_id = $1 \
             ORDER BY ci.id",
        )
        .bind(owner_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    pub async fn find_by_card(&self, card_id: i64) -> Result<Vec<CardInstance>, String> {
        let rows = sqlx::query_as::<_, CardInstanceRow>(
            "SELECT ci.id, ci.card_id, ci.owner_id, ci.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM card_instances ci \
             JOIN cards c ON c.id = ci.card_id \
             JOIN users u ON u.id = ci.owner_id \
             WHERE ci.card_id = $1 \
             ORDER BY ci.id",
        )
        .bind(card_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    pub async fn update_condition(&self, instance_id: i64, condition: CardCondition) -> Result<CardInstance, String> {
        let row = sqlx::query_as::<_, CardInstanceRow>(
            "WITH updated AS ( \
                UPDATE card_instances \
                SET condition = $2 \
                WHERE id = $1 \
                RETURNING id, card_id, owner_id, condition \
            ) \
            SELECT u.id, u.card_id, u.owner_id, u.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             usr.name as owner_name, usr.email as owner_email, usr.hashed_password as owner_hashed_password \
             FROM updated u \
             JOIN cards c ON c.id = u.card_id \
             JOIN users usr ON usr.id = u.owner_id",
        )
        .bind(instance_id)
        .bind(condition.as_str())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}

impl Storage<CardInstance> for CardInstanceStorage {
    async fn find_one(&self, id: u32) -> Result<Option<CardInstance>, String> {
        let row = sqlx::query_as::<_, CardInstanceRow>(
            "SELECT ci.id, ci.card_id, ci.owner_id, ci.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM card_instances ci \
             JOIN cards c ON c.id = ci.card_id \
             JOIN users u ON u.id = ci.owner_id \
             WHERE ci.id = $1",
        )
        .bind(id as i64)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<CardInstance>, String> {
        let ids: Vec<i64> = ids.into_iter().map(|id| id as i64).collect();
        let rows = sqlx::query_as::<_, CardInstanceRow>(
            "SELECT ci.id, ci.card_id, ci.owner_id, ci.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM card_instances ci \
             JOIN cards c ON c.id = ci.card_id \
             JOIN users u ON u.id = ci.owner_id \
             WHERE ci.id = ANY($1) \
             ORDER BY ci.id",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn save_one(&self, data: CardInstance) -> Result<CardInstance, String> {
        let row = sqlx::query_as::<_, CardInstanceRow>(
            "WITH inserted AS ( \
                INSERT INTO card_instances (card_id, owner_id, condition) \
                VALUES ($1, $2, $3) \
                RETURNING id, card_id, owner_id, condition \
            ) \
            SELECT i.id, i.card_id, i.owner_id, i.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM inserted i \
             JOIN cards c ON c.id = i.card_id \
             JOIN users u ON u.id = i.owner_id",
        )
        .bind(data.card_id() as i64)
        .bind(data.owner().id)
        .bind(data.condition().as_str())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn save_many(&self, data: Vec<CardInstance>) -> Result<Vec<CardInstance>, String> {
        let mut results = Vec::new();
        for instance in data {
            results.push(self.save_one(instance).await?);
        }
        Ok(results)
    }

    async fn delete(&self, id: u32) -> Result<CardInstance, String> {
        let row = sqlx::query_as::<_, CardInstanceRow>(
            "WITH deleted AS ( \
                DELETE FROM card_instances \
                WHERE id = $1 \
                RETURNING id, card_id, owner_id, condition \
            ) \
            SELECT d.id, d.card_id, d.owner_id, d.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM deleted d \
             JOIN cards c ON c.id = d.card_id \
             JOIN users u ON u.id = d.owner_id",
        )
        .bind(id as i64)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<CardInstance>, String> {
        let ids: Vec<i64> = ids.into_iter().map(|id| id as i64).collect();
        let rows = sqlx::query_as::<_, CardInstanceRow>(
            "WITH deleted AS ( \
                DELETE FROM card_instances \
                WHERE id = ANY($1) \
                RETURNING id, card_id, owner_id, condition \
            ) \
            SELECT d.id, d.card_id, d.owner_id, d.condition, \
             c.name as card_name, c.description as card_description, \
             c.rarity as card_rarity, c.image_url as card_image_url, \
             u.name as owner_name, u.email as owner_email, u.hashed_password as owner_hashed_password \
             FROM deleted d \
             JOIN cards c ON c.id = d.card_id \
             JOIN users u ON u.id = d.owner_id",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }
}
