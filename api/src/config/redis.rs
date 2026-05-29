use anyhow::Result;
use redis::{aio::ConnectionManager, Client};

pub type RedisPool = ConnectionManager;

pub async fn create_pool(url: &str) -> Result<RedisPool> {
    let client = Client::open(url)?;
    let manager = ConnectionManager::new(client).await?;
    Ok(manager)
}
