use common::{NamedEntity, SQLConnector, Storage};

use crate::{CardTag, CardWithTags, Tag, TagStatistics};

#[derive(Debug, Clone, sqlx::FromRow)]
struct TagRow {
    id: i64,
    name: String,
    tag_type: String,
    description: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
#[allow(dead_code)]
struct CardTagRow {
    card_id: i64,
    tag_id: i64,
}

#[derive(Clone)]
pub struct TagStorage {
    db: SQLConnector,
}

impl TagStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    pub async fn ensure_schema(&self) -> Result<(), String> {
        // Create tags table
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS tags (\
                id BIGSERIAL PRIMARY KEY,\
                name TEXT NOT NULL,\
                tag_type TEXT NOT NULL,\
                description TEXT,\
                UNIQUE(name, tag_type)\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        // Create card_tags junction table
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS card_tags (\
                card_id BIGINT NOT NULL,\
                tag_id BIGINT NOT NULL,\
                PRIMARY KEY (card_id, tag_id),\
                FOREIGN KEY (card_id) REFERENCES cards(id) ON DELETE CASCADE,\
                FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE\
            )",
        )
        .execute(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    fn from_row(row: TagRow) -> Result<Tag, String> {
        let id = i32::try_from(row.id).map_err(|_| "Stored tag id is invalid".to_string())?;
        Ok(Tag::with_id(id, row.name, row.tag_type, row.description))
    }

    /// Add a tag to a card
    pub async fn add_tag_to_card(&self, card_id: i32, tag_id: i32) -> Result<CardTag, String> {
        sqlx::query_as::<_, CardTagRow>(
            "INSERT INTO card_tags (card_id, tag_id) VALUES ($1, $2) \
             ON CONFLICT DO NOTHING \
             RETURNING card_id, tag_id",
        )
        .bind(i64::from(card_id))
        .bind(i64::from(tag_id))
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(CardTag::new(card_id, tag_id))
    }

    /// Remove a tag from a card
    pub async fn remove_tag_from_card(&self, card_id: i32, tag_id: i32) -> Result<(), String> {
        sqlx::query("DELETE FROM card_tags WHERE card_id = $1 AND tag_id = $2")
            .bind(i64::from(card_id))
            .bind(i64::from(tag_id))
            .execute(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    /// Get all tags for a specific card
    pub async fn find_tags_for_card(&self, card_id: i32) -> Result<Vec<Tag>, String> {
        let rows = sqlx::query_as::<_, TagRow>(
            "SELECT t.id, t.name, t.tag_type, t.description \
             FROM tags t \
             INNER JOIN card_tags ct ON t.id = ct.tag_id \
             WHERE ct.card_id = $1 \
             ORDER BY t.tag_type, t.name",
        )
        .bind(i64::from(card_id))
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    /// Get all cards with a specific tag
    pub async fn find_cards_with_tag(&self, tag_id: i32) -> Result<Vec<i32>, String> {
        let rows = sqlx::query_as::<_, (i64,)>(
            "SELECT card_id FROM card_tags WHERE tag_id = $1",
        )
        .bind(i64::from(tag_id))
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter()
            .map(|(id,)| {
                i32::try_from(id).map_err(|_| "Invalid card id".to_string())
            })
            .collect()
    }

    /// Get a card with all its tags
    pub async fn find_card_with_tags(&self, card_id: i32) -> Result<Option<CardWithTags>, String> {
        // First, get the card
        let card_row = sqlx::query_as::<_, crate::storage::CardRow>(
            "SELECT id, name, description, rarity, condition, image_url FROM cards WHERE id = $1",
        )
        .bind(i64::from(card_id))
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        let card_row = match card_row {
            Some(row) => row,
            None => return Ok(None),
        };

        // Then get all tags for this card
        let tags = self.find_tags_for_card(card_id).await?;

        let card_id = i32::try_from(card_row.id)
            .map_err(|_| "Invalid card id".to_string())?;

        Ok(Some(CardWithTags {
            card_id,
            name: card_row.name,
            description: card_row.description,
            rarity: card_row.rarity,
            image_url: card_row.image_url,
            tags,
        }))
    }

    /// Find tags by type
    pub async fn find_by_type(&self, tag_type: &str) -> Result<Vec<Tag>, String> {
        let rows = sqlx::query_as::<_, TagRow>(
            "SELECT id, name, tag_type, description FROM tags WHERE tag_type = $1 ORDER BY name",
        )
        .bind(tag_type)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    /// Find tag by name and type
    pub async fn find_by_name_and_type(
        &self,
        name: &str,
        tag_type: &str,
    ) -> Result<Option<Tag>, String> {
        let row = sqlx::query_as::<_, TagRow>(
            "SELECT id, name, tag_type, description FROM tags \
             WHERE name = $1 AND tag_type = $2",
        )
        .bind(name)
        .bind(tag_type)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        match row {
            Some(row) => Ok(Some(Self::from_row(row)?)),
            None => Ok(None),
        }
    }

    /// Search tags by name (case-insensitive partial match)
    pub async fn search_tags(&self, search_term: &str) -> Result<Vec<Tag>, String> {
        let search_pattern = format!("%{}%", search_term.to_lowercase());
        let rows = sqlx::query_as::<_, TagRow>(
            "SELECT id, name, tag_type, description FROM tags \
             WHERE LOWER(name) LIKE $1 \
             ORDER BY tag_type, name",
        )
        .bind(&search_pattern)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    /// Get tag usage count (how many cards have this tag)
    pub async fn get_tag_usage_count(&self, tag_id: i32) -> Result<i64, String> {
        let result = sqlx::query_as::<_, (i64,)>(
            "SELECT COUNT(*) FROM card_tags WHERE tag_id = $1",
        )
        .bind(i64::from(tag_id))
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(result.0)
    }

    /// Get all cards that have ALL of the specified tags (AND logic)
    pub async fn find_cards_with_all_tags(&self, tag_ids: Vec<i32>) -> Result<Vec<i32>, String> {
        if tag_ids.is_empty() {
            return Ok(Vec::new());
        }

        let tag_count = tag_ids.len() as i64;
        let tag_ids_i64: Vec<i64> = tag_ids.into_iter().map(i64::from).collect();

        let rows = sqlx::query_as::<_, (i64,)>(
            "SELECT card_id \
             FROM card_tags \
             WHERE tag_id = ANY($1) \
             GROUP BY card_id \
             HAVING COUNT(DISTINCT tag_id) = $2",
        )
        .bind(&tag_ids_i64)
        .bind(tag_count)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter()
            .map(|(id,)| i32::try_from(id).map_err(|_| "Invalid card id".to_string()))
            .collect()
    }

    /// Get all cards that have ANY of the specified tags (OR logic)
    pub async fn find_cards_with_any_tags(&self, tag_ids: Vec<i32>) -> Result<Vec<i32>, String> {
        if tag_ids.is_empty() {
            return Ok(Vec::new());
        }

        let tag_ids_i64: Vec<i64> = tag_ids.into_iter().map(i64::from).collect();

        let rows = sqlx::query_as::<_, (i64,)>(
            "SELECT DISTINCT card_id FROM card_tags WHERE tag_id = ANY($1)",
        )
        .bind(&tag_ids_i64)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter()
            .map(|(id,)| i32::try_from(id).map_err(|_| "Invalid card id".to_string()))
            .collect()
    }

    /// Remove all tags from a card
    pub async fn remove_all_tags_from_card(&self, card_id: i32) -> Result<(), String> {
        sqlx::query("DELETE FROM card_tags WHERE card_id = $1")
            .bind(i64::from(card_id))
            .execute(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    /// Get tag statistics for all tags
    pub async fn get_all_tag_statistics(&self) -> Result<Vec<TagStatistics>, String> {
        let rows = sqlx::query_as::<_, (i64, String, String, Option<String>, i64)>(
            "SELECT t.id, t.name, t.tag_type, t.description, COUNT(ct.card_id) as usage_count \
             FROM tags t \
             LEFT JOIN card_tags ct ON t.id = ct.tag_id \
             GROUP BY t.id, t.name, t.tag_type, t.description \
             ORDER BY usage_count DESC, t.tag_type, t.name",
        )
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter()
            .map(|(id, name, tag_type, description, usage_count)| {
                let tag_id = i32::try_from(id).map_err(|_| "Invalid tag id".to_string())?;
                let tag = Tag::with_id(tag_id, name, tag_type, description);
                Ok(TagStatistics {
                    tag,
                    usage_count,
                })
            })
            .collect()
    }

    /// Find all tags (helper method, not part of Storage trait)
    pub async fn find_all_tags(&self) -> Result<Vec<Tag>, String> {
        let rows = sqlx::query_as::<_, TagRow>(
            "SELECT id, name, tag_type, description FROM tags ORDER BY tag_type, name",
        )
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    /// Update a tag (helper method, not part of Storage trait)
    pub async fn update_tag(&self, data: Tag) -> Result<Tag, String> {
        let row = sqlx::query_as::<_, TagRow>(
            "UPDATE tags SET name = $1, tag_type = $2, description = $3 WHERE id = $4 \
             RETURNING id, name, tag_type, description",
        )
        .bind(data.name())
        .bind(data.tag_type_str())
        .bind(data.description())
        .bind(i64::from(data.tag_id()))
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}

impl Storage<Tag> for TagStorage {
    async fn save_one(&self, data: Tag) -> Result<Tag, String> {
        let row = sqlx::query_as::<_, TagRow>(
            "INSERT INTO tags (name, tag_type, description) \
             VALUES ($1, $2, $3) \
             ON CONFLICT (name, tag_type) DO UPDATE SET description = EXCLUDED.description \
             RETURNING id, name, tag_type, description",
        )
        .bind(data.name())
        .bind(data.tag_type_str())
        .bind(data.description())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn save_many(&self, data: Vec<Tag>) -> Result<Vec<Tag>, String> {
        let mut results = Vec::with_capacity(data.len());
        for tag in data {
            let row = sqlx::query_as::<_, TagRow>(
                "INSERT INTO tags (name, tag_type, description) \
                 VALUES ($1, $2, $3) \
                 ON CONFLICT (name, tag_type) DO UPDATE SET description = EXCLUDED.description \
                 RETURNING id, name, tag_type, description",
            )
            .bind(tag.name())
            .bind(tag.tag_type_str())
            .bind(tag.description())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

            results.push(Self::from_row(row)?);
        }

        Ok(results)
    }

    async fn find_one(&self, id: u32) -> Result<Option<Tag>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, TagRow>(
            "SELECT id, name, tag_type, description FROM tags WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        match row {
            Some(row) => Ok(Some(Self::from_row(row)?)),
            None => Ok(None),
        }
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Tag>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, TagRow>(
            "SELECT id, name, tag_type, description FROM tags WHERE id = ANY($1)",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn delete(&self, id: u32) -> Result<Tag, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, TagRow>(
            "DELETE FROM tags WHERE id = $1 \
             RETURNING id, name, tag_type, description",
        )
        .bind(id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Tag>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, TagRow>(
            "DELETE FROM tags WHERE id = ANY($1) \
             RETURNING id, name, tag_type, description",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }
}
