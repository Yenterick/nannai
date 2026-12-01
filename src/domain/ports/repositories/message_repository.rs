use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{error::DomainError, models::message::Message};

#[async_trait]
pub trait MessageRepository: Send + Sync {
    async fn find_by_chat_id(
        &self,
        chat_id: Uuid,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<Message>, DomainError>;
    async fn count_by_chat_id(&self, chat_id: Uuid) -> Result<usize, DomainError>;
    async fn create(&self, message: Message) -> Result<Message, DomainError>;
    async fn delete_by_chat_id(&self, chat_id: Uuid) -> Result<usize, DomainError>;
}
