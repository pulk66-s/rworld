use crate::client::RedisClient;
use crate::error::Result;
use serde::{de::DeserializeOwned, Serialize};
use std::future::Future;

pub struct Cache {
    client: RedisClient,
    prefix: String,
}

impl Cache {
    pub fn new(client: RedisClient, prefix: impl Into<String>) -> Self {
        Self {
            client,
            prefix: prefix.into(),
        }
    }

    fn key(&self, key: &str) -> String {
        if self.prefix.is_empty() {
            key.to_string()
        } else {
            format!("{}:{}", self.prefix, key)
        }
    }

    pub async fn get_or_set<T, F, Fut>(
        &mut self,
        key: &str,
        ttl_seconds: u64,
        compute: F,
    ) -> Result<T>
    where
        T: Serialize + DeserializeOwned,
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        let cache_key = self.key(key);

        if let Some(cached) = self.client.get_json::<T>(&cache_key).await? {
            return Ok(cached);
        }

        let value = compute().await?;

        self.client
            .setex_json(&cache_key, &value, ttl_seconds)
            .await?;

        Ok(value)
    }

    pub async fn set<T: Serialize>(
        &mut self,
        key: &str,
        value: &T,
        ttl_seconds: u64,
    ) -> Result<()> {
        let cache_key = self.key(key);
        self.client
            .setex_json(&cache_key, value, ttl_seconds)
            .await
    }

    pub async fn get<T: DeserializeOwned>(&mut self, key: &str) -> Result<Option<T>> {
        let cache_key = self.key(key);
        self.client.get_json(&cache_key).await
    }

    pub async fn delete(&mut self, key: &str) -> Result<u64> {
        let cache_key = self.key(key);
        self.client.del(&[&cache_key]).await
    }

    pub async fn delete_many(&mut self, keys: &[&str]) -> Result<u64> {
        let cache_keys: Vec<String> = keys.iter().map(|k| self.key(k)).collect();
        let key_refs: Vec<&str> = cache_keys.iter().map(|s| s.as_str()).collect();
        self.client.del(&key_refs).await
    }

    pub async fn delete_pattern(&mut self, pattern: &str) -> Result<u64> {
        let full_pattern = self.key(pattern);
        let keys = self.client.scan_match(&full_pattern).await?;

        if keys.is_empty() {
            return Ok(0);
        }

        let key_refs: Vec<&str> = keys.iter().map(|s| s.as_str()).collect();
        self.client.del(&key_refs).await
    }

    pub async fn exists(&mut self, key: &str) -> Result<bool> {
        let cache_key = self.key(key);
        self.client.exists(&cache_key).await
    }

    pub async fn refresh_ttl(&mut self, key: &str, ttl_seconds: u64) -> Result<bool> {
        let cache_key = self.key(key);
        self.client.expire(&cache_key, ttl_seconds).await
    }
}
