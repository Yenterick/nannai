use async_trait::async_trait;

use crate::domain::models::chat::Chat;

#[async_trait]
pub trait ChatRepository {
    async fn select_all(&self) -> Vec<Chat>;
    async fn create(&self, chat: Chat) -> i64;
    async fn delete(&self, id: i64) -> i64;
}
