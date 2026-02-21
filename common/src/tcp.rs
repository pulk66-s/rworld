use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use std::future::Future;
use serde::{Serialize, de::DeserializeOwned};

pub struct TCPGateway {
    address: String,
}

impl TCPGateway {
    pub fn new(address: String) -> Self {
        Self { address }
    }

    pub async fn start<H, Req, Res, Fut>(self, handler: H) -> Result<(), String>
    where
        H: Fn(Req) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Res, String>> + Send + 'static,
        Req: DeserializeOwned + Send + 'static,
        Res: Serialize + Send + 'static,
    {
        let listener = TcpListener::bind(&self.address)
            .await
            .map_err(|e| format!("Failed to bind to {}: {}", self.address, e))?;

        println!("TCP Gateway listening on: {}", self.address);

        let handler = Arc::new(handler);

        loop {
            let (stream, addr) = listener
                .accept()
                .await
                .map_err(|e| format!("Failed to accept connection: {}", e))?;

            println!("New connection from: {}", addr);

            let handler = Arc::clone(&handler);
            tokio::spawn(async move {
                if let Err(e) = handle_connection(stream, handler).await {
                    eprintln!("Error handling connection: {}", e);
                }
            });
        }
    }
}

async fn handle_connection<H, Req, Res, Fut>(
    mut stream: TcpStream,
    handler: Arc<H>,
) -> Result<(), String>
where
    H: Fn(Req) -> Fut + Send + Sync,
    Fut: Future<Output = Result<Res, String>> + Send,
    Req: DeserializeOwned,
    Res: Serialize,
{
    let mut buffer = vec![0u8; 4096];
    let n = stream
        .read(&mut buffer)
        .await
        .map_err(|e| format!("Failed to read from stream: {}", e))?;

    if n == 0 {
        return Ok(());
    }

    let request: Req = serde_json::from_slice(&buffer[..n])
        .map_err(|e| format!("Failed to deserialize request: {}", e))?;

    let response = handler(request).await?;

    let response_bytes = serde_json::to_vec(&response)
        .map_err(|e| format!("Failed to serialize response: {}", e))?;

    stream
        .write_all(&response_bytes)
        .await
        .map_err(|e| format!("Failed to write to stream: {}", e))?;

    stream
        .flush()
        .await
        .map_err(|e| format!("Failed to flush stream: {}", e))?;

    Ok(())
}

