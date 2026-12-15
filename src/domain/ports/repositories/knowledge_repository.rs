use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::knowledge_chunk::KnowledgeChunk;

#[async_trait]
pub trait KnowledgeRepository: Send + Sync {
    async fn select_all(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<KnowledgeChunk>, DomainError>;
    async fn create(&self, knowledge_chunk: KnowledgeChunk) -> Result<KnowledgeChunk, DomainError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<KnowledgeChunk>, DomainError>;
    async fn search_similar(
        &self,
        query_embedding: Vec<f32>,
    ) -> Result<Vec<KnowledgeChunk>, DomainError>;
    async fn search_in_document(
        &self,
        source: &str,
        query_embedding: Vec<f32>,
        limit: i64,
    ) -> Result<Vec<KnowledgeChunk>, DomainError>;
    async fn delete(&self, id: Uuid) -> Result<usize, DomainError>;
    async fn delete_by_source(&self, source: &str) -> Result<usize, DomainError>;
}
