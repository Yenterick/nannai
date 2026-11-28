use std::time::Duration;

use async_trait::async_trait;
use deadpool_redis::{
    Config, CreatePoolError, Pool, PoolError, Runtime,
    redis::{self, AsyncCommands, RedisError},
};

use crate::domain::{error::DomainError, ports::cache::CachePort};

impl From<RedisError> for DomainError {
    fn from(err: RedisError) -> Self {
        DomainError::Cache(err.to_string())
    }
}

impl From<PoolError> for DomainError {
    fn from(err: PoolError) -> Self {
        DomainError::Cache(err.to_string())
    }
}

impl From<CreatePoolError> for DomainError {
    fn from(err: CreatePoolError) -> Self {
        DomainError::Cache(err.to_string())
    }
}

#[derive(Clone)]
pub struct RedisConnection {
    pub conn: Pool,
}

impl RedisConnection {
    pub fn new(url: &str) -> Result<Self, DomainError> {
        let cfg = Config::from_url(url);
        let pool = cfg.create_pool(Some(Runtime::Tokio1))?;
        Ok(Self { conn: pool })
    }
}

#[async_trait]
impl CachePort for RedisConnection {
    async fn get(&self, key: &str) -> Result<Option<String>, DomainError> {
        let mut conn = self.conn.get().await?;
        let value: Option<String> = conn.get(key).await?;
        Ok(value)
    }

    async fn set(&self, key: &str, value: &str, ttl: Option<Duration>) -> Result<(), DomainError> {
        let mut conn = self.conn.get().await?;
        match ttl {
            Some(ttl) => conn.set_ex::<_, _, ()>(key, value, ttl.as_secs()).await?,
            None => conn.set::<_, _, ()>(key, value).await?,
        }
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<(), DomainError> {
        let mut conn = self.conn.get().await?;
        conn.del::<_, ()>(key).await?;
        Ok(())
    }

    async fn push_list(
        &self,
        key: &str,
        value: &str,
        ttl: Option<Duration>,
    ) -> Result<(), DomainError> {
        let mut conn = self.conn.get().await?;
        let mut pipe = redis::pipe();
        pipe.atomic().rpush(key, value).ignore();
        if let Some(ttl) = ttl {
            pipe.expire(key, ttl.as_secs() as i64).ignore();
        }
        pipe.query_async::<()>(&mut conn).await?;
        Ok(())
    }

    async fn get_list(
        &self,
        key: &str,
        start: isize,
        stop: isize,
    ) -> Result<Vec<String>, DomainError> {
        let mut conn = self.conn.get().await?;
        let values: Vec<String> = conn.lrange(key, start, stop).await?;
        Ok(values)
    }
}
