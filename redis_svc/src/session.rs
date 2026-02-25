use crate::client::RedisClient;
use crate::error::Result;
use serde::{Serialize, de::DeserializeOwned};

pub struct SessionManager {
    client: RedisClient,
    prefix: String,
    default_ttl: u64,
}

impl SessionManager {
    pub fn new(client: RedisClient, prefix: impl Into<String>, default_ttl: u64) -> Self {
        Self {
            client,
            prefix: prefix.into(),
            default_ttl,
        }
    }

    fn session_key(&self, session_id: &str) -> String {
        format!("{}:session:{}", self.prefix, session_id)
    }

    pub async fn set<T: Serialize>(&mut self, session_id: &str, data: &T) -> Result<()> {
        self.set_with_ttl(session_id, data, self.default_ttl).await
    }

    pub async fn set_with_ttl<T: Serialize>(
        &mut self,
        session_id: &str,
        data: &T,
        ttl_seconds: u64,
    ) -> Result<()> {
        let key = self.session_key(session_id);
        self.client.setex_json(&key, data, ttl_seconds).await
    }

    pub async fn get<T: DeserializeOwned>(&mut self, session_id: &str) -> Result<Option<T>> {
        let key = self.session_key(session_id);
        self.client.get_json(&key).await
    }

    pub async fn delete(&mut self, session_id: &str) -> Result<bool> {
        let key = self.session_key(session_id);
        let deleted = self.client.del(&[&key]).await?;
        Ok(deleted > 0)
    }

    pub async fn exists(&mut self, session_id: &str) -> Result<bool> {
        let key = self.session_key(session_id);
        self.client.exists(&key).await
    }

    pub async fn refresh(&mut self, session_id: &str) -> Result<bool> {
        self.refresh_with_ttl(session_id, self.default_ttl).await
    }

    pub async fn refresh_with_ttl(&mut self, session_id: &str, ttl_seconds: u64) -> Result<bool> {
        let key = self.session_key(session_id);
        self.client.expire(&key, ttl_seconds).await
    }

    pub async fn ttl(&mut self, session_id: &str) -> Result<i64> {
        let key = self.session_key(session_id);
        self.client.ttl(&key).await
    }

    pub async fn set_field(&mut self, session_id: &str, field: &str, value: &str) -> Result<()> {
        let key = self.session_key(session_id);
        self.client.hset(&key, field, value).await?;
        self.refresh(session_id).await?;
        Ok(())
    }

    pub async fn get_field(&mut self, session_id: &str, field: &str) -> Result<Option<String>> {
        let key = self.session_key(session_id);
        self.client.hget(&key, field).await
    }

    pub async fn delete_field(&mut self, session_id: &str, field: &str) -> Result<bool> {
        let key = self.session_key(session_id);
        let deleted = self.client.hdel(&key, &[field]).await?;
        Ok(deleted > 0)
    }
}
