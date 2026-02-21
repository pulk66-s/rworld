use common::{SQLConnector, Storage};

use crate::{User, UserLookupStorage};

#[derive(Clone)]
pub struct UserStorage {
    db: SQLConnector,
}

impl UserStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }
}

impl Storage<User> for UserStorage {
    async fn save_one(&self, data: User) -> Result<User, String> {
        let row = sqlx::query_as::<_, User>(
            "INSERT INTO users (name, email, hashed_password) VALUES ($1, $2, $3) RETURNING id, name, email, hashed_password",
        )
        .bind(&data.name)
        .bind(&data.email)
        .bind(&data.hashed_password)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(row)
    }

    async fn save_many(&self, data: Vec<User>) -> Result<Vec<User>, String> {
        let mut results = Vec::with_capacity(data.len());
        for user in data {
            let row = sqlx::query_as::<_, User>(
                "INSERT INTO users (name, email, hashed_password) VALUES ($1, $2, $3) RETURNING id, name, email, hashed_password",
            )
            .bind(&user.name)
            .bind(&user.email)
            .bind(&user.hashed_password)
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

            results.push(row);
        }
        Ok(results)
    }

    async fn find_one(&self, id: u32) -> Result<Option<User>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, User>(
            "SELECT id, name, email, hashed_password FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(row)
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<User>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, User>(
            "SELECT id, name, email, hashed_password FROM users WHERE id = ANY($1)",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(rows)
    }

    async fn delete(&self, id: u32) -> Result<User, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, User>(
            "DELETE FROM users WHERE id = $1 RETURNING id, name, email, hashed_password",
        )
        .bind(id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<User>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, User>(
            "DELETE FROM users WHERE id = ANY($1) RETURNING id, name, email, hashed_password",
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(rows)
    }
}

impl UserLookupStorage for UserStorage {
    async fn find_by_name(&self, name: &str) -> Result<Option<User>, String> {
        let row = sqlx::query_as::<_, User>(
            "SELECT id, name, email, hashed_password FROM users WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(row)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, String> {
        let row = sqlx::query_as::<_, User>(
            "SELECT id, name, email, hashed_password FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Ok(row)
    }
}
