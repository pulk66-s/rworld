use common::{SQLConnector, Storage};

use crate::permissions::{Permission, PermissionAction, PermissionTarget};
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
pub struct PermissionStorage<T: PermissionTarget, A: PermissionAction> {
    db: SQLConnector,
    _phantom_target: std::marker::PhantomData<T>,
    _phantom_action: std::marker::PhantomData<A>,
}

impl<T: PermissionTarget, A: PermissionAction> PermissionStorage<T, A> {
    pub fn new(db: SQLConnector) -> Self {
        Self { 
            db,
            _phantom_target: std::marker::PhantomData,
            _phantom_action: std::marker::PhantomData,
        }
    }

    fn from_row(row: PermissionRow) -> Result<Permission<T, A>, String> {
        let target = T::from_str(&row.service)?;
        let action = A::from_str(&row.action)?;

        let user = User {
            id: row.user_id,
            name: row.user_name,
            email: row.user_email,
            hashed_password: row.user_hashed_password,
        };

        Ok(Permission::new(user, target, action))
    }
}

impl<T: PermissionTarget, A: PermissionAction> Storage<Permission<T, A>> for PermissionStorage<T, A> {
    async fn delete(&self, id: u32) -> Result<Permission<T, A>, String> {
        let user_id = i64::from(id);
        let row = sqlx::query_as::<_, PermissionRow>(
            "WITH deleted AS ( \
                DELETE FROM permissions \
                WHERE ctid IN ( \
                    SELECT ctid FROM permissions WHERE user_id = $1 LIMIT 1 \
                ) \
                RETURNING user_id, service, action \
            ) \
            SELECT d.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, d.service, d.action \
            FROM deleted d \
            JOIN users u ON u.id = d.user_id",
        )
        .bind(user_id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String> {
        let user_ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, PermissionRow>(
            "WITH deleted AS ( \
                DELETE FROM permissions \
                WHERE user_id = ANY($1) \
                RETURNING user_id, service, action \
            ) \
            SELECT d.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, d.service, d.action \
            FROM deleted d \
            JOIN users u ON u.id = d.user_id",
        )
        .bind(&user_ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String> {
        let user_ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, PermissionRow>(
            "SELECT p.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, p.service, p.action \
            FROM permissions p \
            JOIN users u ON u.id = p.user_id \
            WHERE p.user_id = ANY($1)",
        )
        .bind(&user_ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_one(&self, id: u32) -> Result<Option<Permission<T, A>>, String> {
        let user_id = i64::from(id);
        let row = sqlx::query_as::<_, PermissionRow>(
            "SELECT p.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, p.service, p.action \
            FROM permissions p \
            JOIN users u ON u.id = p.user_id \
            WHERE p.user_id = $1 \
            ORDER BY p.service, p.action \
            LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn save_many(&self, data: Vec<Permission<T, A>>) -> Result<Vec<Permission<T, A>>, String> {
        let mut results = Vec::with_capacity(data.len());
        for permission in data {
            results.push(self.save_one(permission).await?);
        }

        Ok(results)
    }

    async fn save_one(&self, data: Permission<T, A>) -> Result<Permission<T, A>, String> {
        let row = sqlx::query_as::<_, PermissionRow>(
            "WITH inserted AS ( \
                INSERT INTO permissions (user_id, service, action) \
                VALUES ($1, $2, $3) \
                RETURNING user_id, service, action \
            ) \
            SELECT i.user_id, u.name AS user_name, u.email AS user_email, u.hashed_password AS user_hashed_password, i.service, i.action \
            FROM inserted i \
            JOIN users u ON u.id = i.user_id",
        )
        .bind(data.user().id)
        .bind(data.target().as_str())
        .bind(data.action().as_str())
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DefaultActionPermission, DefaultServiceList};

    #[test]
    fn test_permission_row_to_permission_conversion() {
        let row = PermissionRow {
            user_id: 1,
            user_name: "TestUser".to_string(),
            user_email: "test@example.com".to_string(),
            user_hashed_password: "hashed".to_string(),
            service: "item".to_string(),
            action: "create".to_string(),
        };

        let result = PermissionStorage::<DefaultServiceList, DefaultActionPermission>::from_row(row);
        assert!(result.is_ok());
        
        let permission = result.unwrap();
        assert_eq!(permission.user().id, 1);
        assert_eq!(permission.user().name, "TestUser");
        assert_eq!(permission.target().as_str(), "item");
        assert_eq!(permission.action().as_str(), "create");
    }

    #[test]
    fn test_permission_row_invalid_service() {
        let row = PermissionRow {
            user_id: 1,
            user_name: "TestUser".to_string(),
            user_email: "test@example.com".to_string(),
            user_hashed_password: "hashed".to_string(),
            service: "invalid_service".to_string(),
            action: "create".to_string(),
        };

        let result = PermissionStorage::<DefaultServiceList, DefaultActionPermission>::from_row(row);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid service list value"));
    }

    #[test]
    fn test_permission_row_invalid_action() {
        let row = PermissionRow {
            user_id: 1,
            user_name: "TestUser".to_string(),
            user_email: "test@example.com".to_string(),
            user_hashed_password: "hashed".to_string(),
            service: "item".to_string(),
            action: "invalid_action".to_string(),
        };

        let result = PermissionStorage::<DefaultServiceList, DefaultActionPermission>::from_row(row);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid action permission"));
    }

    // Test custom types with storage
    #[derive(Debug, Clone)]
    enum CustomAction {
        Upload,
        Download,
    }

    impl PermissionAction for CustomAction {
        fn as_str(&self) -> &str {
            match self {
                CustomAction::Upload => "upload",
                CustomAction::Download => "download",
            }
        }

        fn from_str(value: &str) -> Result<Self, String> {
            match value {
                "upload" => Ok(CustomAction::Upload),
                "download" => Ok(CustomAction::Download),
                other => Err(format!("Invalid custom action: {}", other)),
            }
        }
    }

    #[derive(Debug, Clone)]
    enum CustomResource {
        Document,
        Image,
    }

    impl PermissionTarget for CustomResource {
        fn as_str(&self) -> &str {
            match self {
                CustomResource::Document => "document",
                CustomResource::Image => "image",
            }
        }

        fn from_str(value: &str) -> Result<Self, String> {
            match value {
                "document" => Ok(CustomResource::Document),
                "image" => Ok(CustomResource::Image),
                other => Err(format!("Invalid custom resource: {}", other)),
            }
        }
    }

    #[test]
    fn test_custom_permission_row_conversion() {
        let row = PermissionRow {
            user_id: 5,
            user_name: "CustomUser".to_string(),
            user_email: "custom@example.com".to_string(),
            user_hashed_password: "hashed_custom".to_string(),
            service: "document".to_string(),
            action: "upload".to_string(),
        };

        let result = PermissionStorage::<CustomResource, CustomAction>::from_row(row);
        assert!(result.is_ok());
        
        let permission = result.unwrap();
        assert_eq!(permission.user().id, 5);
        assert_eq!(permission.target().as_str(), "document");
        assert_eq!(permission.action().as_str(), "upload");
    }

    #[test]
    fn test_storage_phantom_data_no_overhead() {
        // Ensure PhantomData doesn't add runtime overhead
        use std::mem::size_of;
        
        // The storage should only have the size of SQLConnector
        // PhantomData is zero-sized
        let storage_size = size_of::<PermissionStorage<DefaultServiceList, DefaultActionPermission>>();
        let connector_size = size_of::<SQLConnector>();
        
        assert_eq!(storage_size, connector_size);
    }
}
