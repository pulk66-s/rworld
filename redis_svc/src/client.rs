use crate::config::RedisConfig;
use crate::error::{RedisError, Result};
use redis::aio::ConnectionManager;
use redis::{AsyncCommands, Client};
use serde::{de::DeserializeOwned, Serialize};

#[derive(Clone)]
pub struct RedisClient {
    manager: ConnectionManager,
}

impl RedisClient {
    pub async fn new(config: RedisConfig) -> Result<Self> {
        let client = Client::open(config.connection_string())
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        let manager = ConnectionManager::new(client)
            .await
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        Ok(Self { manager })
    }

    pub async fn from_url(url: &str) -> Result<Self> {
        let client = Client::open(url)
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        let manager = ConnectionManager::new(client)
            .await
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        Ok(Self { manager })
    }

    pub async fn ping(&mut self) -> Result<String> {
        redis::cmd("PING")
            .query_async(&mut self.manager)
            .await
            .map_err(Into::into)
    }

    pub async fn set(&mut self, key: &str, value: &str) -> Result<()> {
        let _: () = self.manager.set(key, value).await?;
        Ok(())
    }

    pub async fn setex(&mut self, key: &str, value: &str, seconds: u64) -> Result<()> {
        let _: () = self.manager.set_ex(key, value, seconds).await?;
        Ok(())
    }

    pub async fn setnx(&mut self, key: &str, value: &str) -> Result<bool> {
        let result: bool = self.manager.set_nx(key, value).await?;
        Ok(result)
    }

    pub async fn get(&mut self, key: &str) -> Result<Option<String>> {
        let result: Option<String> = self.manager.get(key).await?;
        Ok(result)
    }

    pub async fn mget(&mut self, keys: &[&str]) -> Result<Vec<Option<String>>> {
        let result: Vec<Option<String>> = self.manager.get(keys).await?;
        Ok(result)
    }

    pub async fn del(&mut self, keys: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.del(keys).await?;
        Ok(result)
    }

    pub async fn exists(&mut self, key: &str) -> Result<bool> {
        let result: bool = self.manager.exists(key).await?;
        Ok(result)
    }

    pub async fn expire(&mut self, key: &str, seconds: u64) -> Result<bool> {
        let result: bool = self.manager.expire(key, seconds as i64).await?;
        Ok(result)
    }

    pub async fn ttl(&mut self, key: &str) -> Result<i64> {
        let result: i64 = self.manager.ttl(key).await?;
        Ok(result)
    }

    pub async fn incr(&mut self, key: &str) -> Result<i64> {
        let result: i64 = self.manager.incr(key, 1).await?;
        Ok(result)
    }

    pub async fn incrby(&mut self, key: &str, increment: i64) -> Result<i64> {
        let result: i64 = self.manager.incr(key, increment).await?;
        Ok(result)
    }

    pub async fn decr(&mut self, key: &str) -> Result<i64> {
        let result: i64 = self.manager.decr(key, 1).await?;
        Ok(result)
    }

    pub async fn set_json<T: Serialize>(&mut self, key: &str, value: &T) -> Result<()> {
        let json = serde_json::to_string(value)?;
        self.set(key, &json).await
    }

    pub async fn setex_json<T: Serialize>(
        &mut self,
        key: &str,
        value: &T,
        seconds: u64,
    ) -> Result<()> {
        let json = serde_json::to_string(value)?;
        self.setex(key, &json, seconds).await
    }

    pub async fn get_json<T: DeserializeOwned>(&mut self, key: &str) -> Result<Option<T>> {
        match self.get(key).await? {
            Some(json) => {
                let value = serde_json::from_str(&json)
                    .map_err(|e| RedisError::DeserializationError(e.to_string()))?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    pub async fn hset(&mut self, key: &str, field: &str, value: &str) -> Result<bool> {
        let result: bool = self.manager.hset(key, field, value).await?;
        Ok(result)
    }

    pub async fn hget(&mut self, key: &str, field: &str) -> Result<Option<String>> {
        let result: Option<String> = self.manager.hget(key, field).await?;
        Ok(result)
    }

    pub async fn hgetall(&mut self, key: &str) -> Result<Vec<(String, String)>> {
        let result: Vec<(String, String)> = self.manager.hgetall(key).await?;
        Ok(result)
    }

    pub async fn hdel(&mut self, key: &str, fields: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.hdel(key, fields).await?;
        Ok(result)
    }

    pub async fn hexists(&mut self, key: &str, field: &str) -> Result<bool> {
        let result: bool = self.manager.hexists(key, field).await?;
        Ok(result)
    }

    pub async fn hkeys(&mut self, key: &str) -> Result<Vec<String>> {
        let result: Vec<String> = self.manager.hkeys(key).await?;
        Ok(result)
    }

    pub async fn hvals(&mut self, key: &str) -> Result<Vec<String>> {
        let result: Vec<String> = self.manager.hvals(key).await?;
        Ok(result)
    }

    pub async fn hlen(&mut self, key: &str) -> Result<u64> {
        let result: u64 = self.manager.hlen(key).await?;
        Ok(result)
    }

    pub async fn lpush(&mut self, key: &str, values: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.lpush(key, values).await?;
        Ok(result)
    }

    pub async fn rpush(&mut self, key: &str, values: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.rpush(key, values).await?;
        Ok(result)
    }

    pub async fn lpop(&mut self, key: &str) -> Result<Option<String>> {
        let result: Option<String> = self.manager.lpop(key, None).await?;
        Ok(result)
    }

    pub async fn rpop(&mut self, key: &str) -> Result<Option<String>> {
        let result: Option<String> = self.manager.rpop(key, None).await?;
        Ok(result)
    }

    pub async fn lrange(&mut self, key: &str, start: isize, stop: isize) -> Result<Vec<String>> {
        let result: Vec<String> = self.manager.lrange(key, start, stop).await?;
        Ok(result)
    }

    pub async fn llen(&mut self, key: &str) -> Result<u64> {
        let result: u64 = self.manager.llen(key).await?;
        Ok(result)
    }

    pub async fn sadd(&mut self, key: &str, members: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.sadd(key, members).await?;
        Ok(result)
    }

    pub async fn srem(&mut self, key: &str, members: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.srem(key, members).await?;
        Ok(result)
    }

    pub async fn smembers(&mut self, key: &str) -> Result<Vec<String>> {
        let result: Vec<String> = self.manager.smembers(key).await?;
        Ok(result)
    }

    pub async fn sismember(&mut self, key: &str, member: &str) -> Result<bool> {
        let result: bool = self.manager.sismember(key, member).await?;
        Ok(result)
    }

    pub async fn scard(&mut self, key: &str) -> Result<u64> {
        let result: u64 = self.manager.scard(key).await?;
        Ok(result)
    }

    pub async fn zadd(&mut self, key: &str, members: &[(f64, &str)]) -> Result<u64> {
        let result: u64 = self.manager.zadd_multiple(key, members).await?;
        Ok(result)
    }

    pub async fn zrem(&mut self, key: &str, members: &[&str]) -> Result<u64> {
        let result: u64 = self.manager.zrem(key, members).await?;
        Ok(result)
    }

    pub async fn zrange(&mut self, key: &str, start: isize, stop: isize) -> Result<Vec<String>> {
        let result: Vec<String> = self.manager.zrange(key, start, stop).await?;
        Ok(result)
    }

    pub async fn zrange_withscores(
        &mut self,
        key: &str,
        start: isize,
        stop: isize,
    ) -> Result<Vec<(String, f64)>> {
        let result: Vec<(String, f64)> = self.manager.zrange_withscores(key, start, stop).await?;
        Ok(result)
    }

    pub async fn zrangebyscore(
        &mut self,
        key: &str,
        min: f64,
        max: f64,
    ) -> Result<Vec<String>> {
        let result: Vec<String> = self.manager.zrangebyscore(key, min, max).await?;
        Ok(result)
    }

    pub async fn zscore(&mut self, key: &str, member: &str) -> Result<Option<f64>> {
        let result: Option<f64> = self.manager.zscore(key, member).await?;
        Ok(result)
    }

    pub async fn zcard(&mut self, key: &str) -> Result<u64> {
        let result: u64 = self.manager.zcard(key).await?;
        Ok(result)
    }

    pub async fn scan_match(&mut self, pattern: &str) -> Result<Vec<String>> {
        let mut keys = Vec::new();
        let mut cursor = 0;

        loop {
            let (new_cursor, batch): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(pattern)
                .arg("COUNT")
                .arg(100)
                .query_async(&mut self.manager)
                .await?;

            keys.extend(batch);
            cursor = new_cursor;

            if cursor == 0 {
                break;
            }
        }

        Ok(keys)
    }

    pub async fn flushdb(&mut self) -> Result<()> {
        let _: () = redis::cmd("FLUSHDB")
            .query_async(&mut self.manager)
            .await?;
        Ok(())
    }

    pub async fn info(&mut self) -> Result<String> {
        let result: String = redis::cmd("INFO")
            .query_async(&mut self.manager)
            .await?;
        Ok(result)
    }
}
