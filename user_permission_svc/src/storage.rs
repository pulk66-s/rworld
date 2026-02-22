use common::{SQLConnector, Storage};

use crate::permissions::{ActionPermission, Permission, ServiceList};
use user::User;

#[derive(Debug, Clone, sqlx::FromRow)]
struct PermissionRow {
    user_id: i64,
    user_name: String,
    user_email: String,
    user_hashed_password: String,
    service: String,
    action: String,
}

#[derive(Clone)]
pub struct PermissionStorage {
    db: SQLConnector,
}

impl PermissionStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    fn from_row(row: PermissionRow) -> Result<Permission, String> {
        let service = ServiceList::from_str(&row.service)?;
        let action = ActionPermission::from_str(&row.action)?;

        let user = User {
            id: row.user_id,
            name: row.user_name,
            email: row.user_email,
            hashed_password: row.user_hashed_password,
        };

        Ok(Permission::new(user, service, action))
    }
}

impl Storage<Permission> for PermissionStorage {
    async fn delete(&self, id: u32) -> Result<Permission, String> {
        let user_id = i64::from(id);
        let row = sqlx::query_as::<_, PermissionRow>(
            "WITH deleted AS (\
                DELETE FROM permissions\
                WHERE ctid IN (\
                    SELECT ctid FROM permissions WHERE user_id = $1 LIMIT 1\
                )\
                RETURNING user_id, service, action\
            )\
            SELECT d.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, d.service, d.action\
            FROM deleted d\
            JOIN users u ON u.id = d.user_id",
        )
        .bind(user_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Permission>, String> {
        let user_ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, PermissionRow>(
            "WITH deleted AS (\
                DELETE FROM permissions\
                WHERE user_id = ANY($1)\
                RETURNING user_id, service, action\
            )\
            SELECT d.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, d.service, d.action\
            FROM deleted d\
            JOIN users u ON u.id = d.user_id",
        )
        .bind(&user_ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Permission>, String> {
        let user_ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, PermissionRow>(
            "SELECT p.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, p.service, p.action\
            FROM permissions p\
            JOIN users u ON u.id = p.user_id\
            WHERE p.user_id = ANY($1)",
        )
        .bind(&user_ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_one(&self, id: u32) -> Result<Option<Permission>, String> {
        let user_id = i64::from(id);
        let row = sqlx::query_as::<_, PermissionRow>(
            "SELECT p.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, p.service, p.action\
            FROM permissions p\
            JOIN users u ON u.id = p.user_id\
            WHERE p.user_id = $1\
            ORDER BY p.service, p.action\
            LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn save_many(&self, data: Vec<Permission>) -> Result<Vec<Permission>, String> {
        let mut results = Vec::with_capacity(data.len());
        for permission in data {
            results.push(self.save_one(permission).await?);
        }

        Ok(results)
    }

    async fn save_one(&self, data: Permission) -> Result<Permission, String> {
        let row = sqlx::query_as::<_, PermissionRow>(
            "WITH upserted AS (\
                INSERT INTO permissions (user_id, service, action)\
                VALUES ($1, $2, $3)\
                ON CONFLICT (user_id, service, action)\
                DO UPDATE SET service = EXCLUDED.service\
                RETURNING user_id, service, action\
            )\
            SELECT p.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, p.service, p.action\
            FROM upserted p\
            JOIN users u ON u.id = p.user_id",
        )
        .bind(data.user().id)
        .bind(data.svc().as_str())
        .bind(data.action().as_str())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}
