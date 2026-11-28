use crate::domain::{error::DomainError, ports::cache::CachePort};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

impl From<serde_json::Error> for DomainError {
    fn from(err: serde_json::Error) -> Self {
        DomainError::Serialization(err.to_string())
    }
}
pub struct MemoryService {
    pub cache_conn: Arc<dyn CachePort>,
    pub session_ttl: Duration,
}

impl MemoryService {
    pub fn new(cache_conn: Arc<dyn CachePort>, session_ttl: Duration) -> Self {
        Self {
            cache_conn,
            session_ttl,
        }
    }

    pub async fn append_message(
        &self,
        session_id: Uuid,
        role: &str,
        content: &str,
    ) -> Result<(), DomainError> {
        let payload = json!({
            "role": role,
            "content": content,
        })
        .to_string();

        self.cache_conn
            .push_list(
                &format!("chat:history:{session_id}"),
                &payload,
                Some(self.session_ttl),
            )
            .await
    }

    pub async fn get_recent_history(
        &self,
        session_id: Uuid,
        limit: isize,
    ) -> Result<Vec<Value>, DomainError> {
        let raw_messages = self
            .cache_conn
            .get_list(&format!("chat:history:{session_id}"), -limit, -1)
            .await?;

        let parsed = raw_messages
            .into_iter()
            .map(|raw| serde_json::from_str::<Value>(&raw))
            .collect::<Result<Vec<Value>, _>>()?;

        Ok(parsed)
    }
}
