use crate::error::{RedisError, Result};
use async_trait::async_trait;
use redis::aio::ConnectionManager;
use redis::{AsyncCommands, Client};
use serde::Serialize;

#[async_trait]
pub trait PubSubPublisher {
    async fn publish(&mut self, channel: &str, message: &str) -> Result<u64>;
    async fn publish_json<T: Serialize + Send + Sync>(
        &mut self,
        channel: &str,
        message: &T,
    ) -> Result<u64>;
}

#[derive(Clone)]
pub struct Publisher {
    manager: ConnectionManager,
}

impl Publisher {
    pub async fn new(connection_string: &str) -> Result<Self> {
        let client = Client::open(connection_string)
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        let manager = ConnectionManager::new(client)
            .await
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        Ok(Self { manager })
    }
}

#[async_trait]
impl PubSubPublisher for Publisher {
    async fn publish(&mut self, channel: &str, message: &str) -> Result<u64> {
        let count: u64 = self.manager.publish(channel, message).await?;
        Ok(count)
    }

    async fn publish_json<T: Serialize + Send + Sync>(
        &mut self,
        channel: &str,
        message: &T,
    ) -> Result<u64> {
        let json = serde_json::to_string(message)?;
        self.publish(channel, &json).await
    }
}
