use common::{NamedEntity, SQLConnector, Storage};

use crate::Frame;

#[derive(Debug, Clone, sqlx::FromRow)]
struct FrameRow {
    id: i64,
    name: String,
    media_url: String,
}

pub struct FrameStorage {
    db: SQLConnector,
}

impl FrameStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    fn from_row(row: FrameRow) -> Result<Frame, String> {
        let id = u32::try_from(row.id).map_err(|_| "Stored frame id is invalid".to_string())?;
        Ok(Frame::with_id(id, row.name, row.media_url))
    }
}

impl Storage<Frame> for FrameStorage {
    async fn delete(&self, id: u32) -> Result<Frame, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, FrameRow>(
            "DELETE FROM frames WHERE id = $1 RETURNING id, name, media_url"
        )
            .bind(id)
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Frame>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, FrameRow>(
            "DELETE FROM frames WHERE id = ANY($1) RETURNING id, name, media_url"
        )
            .bind(&ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Frame>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, FrameRow>(
            "SELECT id, name, media_url FROM frames WHERE id = ANY($1)"
        )
            .bind(&ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_one(&self, id: u32) -> Result<Option<Frame>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, FrameRow>(
            "SELECT id, name, media_url FROM frames WHERE id = $1"
        )
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn save_one(&self, frame: Frame) -> Result<Frame, String> {
        let row = sqlx::query_as::<_, FrameRow>(
            "INSERT INTO frames (name, media_url) VALUES ($1, $2) RETURNING id, name, media_url"
        )
            .bind(frame.name())
            .bind(frame.media_url())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn save_many(&self, frames: Vec<Frame>) -> Result<Vec<Frame>, String> {
        let mut results = Vec::with_capacity(frames.len());
        for frame in frames {
            let row = sqlx::query_as::<_, FrameRow>(
                "INSERT INTO frames (name, media_url) VALUES ($1, $2) RETURNING id, name, media_url"
            )
                .bind(frame.name())
                .bind(frame.media_url())
                .fetch_one(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

            results.push(Self::from_row(row)?);
        }
        Ok(results)
    }
}
