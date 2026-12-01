use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::chat::Chat;

#[async_trait]
pub trait ChatRepository: Send + Sync {
    async fn select_all(&self, page: usize, page_size: usize) -> Result<Vec<Chat>, DomainError>;
    async fn count(&self) -> Result<usize, DomainError>;
    async fn create(&self, chat: Chat) -> Result<Chat, DomainError>;
    /// Marks the chat as active now (bumps `updated_at`).
    async fn touch(&self, id: Uuid) -> Result<(), DomainError>;
    async fn delete(&self, id: Uuid) -> Result<usize, DomainError>;
}
