use crate::domain::models::message::Message;
use async_trait::async_trait;

#[async_trait]
pub trait MemoryStore: Send + Sync {
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), String>;
    async fn get_history(&self, session_id: &str, limit: usize) -> Result<Vec<Message>, String>;
}
