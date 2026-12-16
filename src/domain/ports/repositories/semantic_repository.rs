use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::semantic_memory::SemanticMemory;

#[async_trait]
pub trait SemanticRepository: Send + Sync {
    async fn select_all(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<SemanticMemory>, DomainError>;
    async fn count(&self) -> Result<usize, DomainError>;
    async fn create(&self, semantic_memory: SemanticMemory) -> Result<SemanticMemory, DomainError>;
    async fn delete(&self, id: Uuid) -> Result<usize, DomainError>;
}
