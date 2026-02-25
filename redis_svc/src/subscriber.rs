use crate::error::{RedisError, Result};
use async_trait::async_trait;
use futures_util::stream::StreamExt;
use redis::Client;
use serde::de::DeserializeOwned;
use std::future::Future;

#[derive(Debug, Clone)]
pub struct Message {
    pub channel: String,
    pub payload: String,
}

impl Message {
    pub fn as_str(&self) -> &str {
        &self.payload
    }

    pub fn parse_json<T: DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_str(&self.payload)
            .map_err(|e| RedisError::DeserializationError(e.to_string()))
    }
}

#[async_trait]
pub trait MessageHandler: Send {
    async fn handle(&mut self, message: Message) -> Result<()>;
}

#[async_trait]
impl<F, Fut> MessageHandler for F
where
    F: FnMut(Message) -> Fut + Send,
    Fut: Future<Output = Result<()>> + Send,
{
    async fn handle(&mut self, message: Message) -> Result<()> {
        self(message).await
    }
}

pub struct Subscriber {
    pubsub: redis::aio::PubSub,
}

impl Subscriber {
    pub async fn new(connection_string: &str) -> Result<Self> {
        let client = Client::open(connection_string)
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        let pubsub = client
            .get_async_pubsub()
            .await
            .map_err(|e| RedisError::ConnectionError(e.to_string()))?;

        Ok(Self { pubsub })
    }

    pub async fn subscribe(mut self, channels: &[&str]) -> Result<Self> {
        self.pubsub.subscribe(channels).await?;
        Ok(self)
    }

    pub async fn psubscribe(mut self, patterns: &[&str]) -> Result<Self> {
        self.pubsub.psubscribe(patterns).await?;
        Ok(self)
    }

    pub async fn next(&mut self) -> Result<Message> {
        let msg =
            self.pubsub.on_message().next().await.ok_or_else(|| {
                RedisError::InternalError("No more messages available".to_string())
            })?;

        Ok(Message {
            channel: msg.get_channel_name().to_string(),
            payload: msg.get_payload().unwrap_or_default(),
        })
    }

    pub async fn listen<H>(mut self, mut handler: H) -> Result<()>
    where
        H: MessageHandler,
    {
        loop {
            match self.next().await {
                Ok(msg) => {
                    if let Err(e) = handler.handle(msg).await {
                        tracing::error!("Handler error: {}", e);
                    }
                }
                Err(e) => {
                    tracing::error!("Error receiving message: {}", e);
                    return Err(e);
                }
            }
        }
    }
}
