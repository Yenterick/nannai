use std::sync::Arc;

use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::knowledge_chunk::KnowledgeChunk;
use crate::domain::ports::embedding_provider::{EmbeddingProvider, EmbeddingPurpose};
use crate::domain::ports::repositories::knowledge_repository::KnowledgeRepository;

const CHUNK_SIZE: usize = 1000;
const CHUNK_OVERLAP: usize = 200;
const EMBEDDING_BATCH_SIZE: usize = 64;

pub struct KnowledgeService {
    pub embedding_provider: Arc<dyn EmbeddingProvider>,
    pub knowledge_repository: Arc<dyn KnowledgeRepository>,
}

impl KnowledgeService {
    pub fn new(
        embedding_provider: Arc<dyn EmbeddingProvider>,
        knowledge_repository: Arc<dyn KnowledgeRepository>,
    ) -> Self {
        Self {
            embedding_provider,
            knowledge_repository,
        }
    }

    pub async fn ingest(
        &self,
        source: &str,
        text: &str,
    ) -> Result<Vec<KnowledgeChunk>, DomainError> {
        let pieces = split_into_chunks(text, CHUNK_SIZE, CHUNK_OVERLAP);
        self.knowledge_repository.delete_by_source(source).await?;
        let mut stored = Vec::with_capacity(pieces.len());

        for batch in pieces.chunks(EMBEDDING_BATCH_SIZE) {
            let embeddings = self
                .embedding_provider
                .embed_texts(batch.to_vec(), EmbeddingPurpose::Document)
                .await?;

            if embeddings.len() != batch.len() {
                return Err(DomainError::Internal(format!(
                    "expected {} embeddings, got {}",
                    batch.len(),
                    embeddings.len()
                )));
            }

            for (content, embedding) in batch.iter().zip(embeddings) {
                let chunk = KnowledgeChunk::new(source.to_owned(), content.clone(), embedding);
                stored.push(self.knowledge_repository.create(chunk).await?);
            }
        }

        Ok(stored)
    }

    pub async fn search(&self, query: &str) -> Result<Vec<KnowledgeChunk>, DomainError> {
        let query_embedding = self
            .embedding_provider
            .embed_text(query, EmbeddingPurpose::Query)
            .await?;
        self.knowledge_repository
            .search_similar(query_embedding)
            .await
    }

    pub async fn search_in_document(
        &self,
        source: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<KnowledgeChunk>, DomainError> {
        let query_embedding = self
            .embedding_provider
            .embed_text(query, EmbeddingPurpose::Query)
            .await?;
        self.knowledge_repository
            .search_in_document(source, query_embedding, limit)
            .await
    }

    pub async fn build_context(&self, query: &str) -> Result<String, DomainError> {
        let chunks = self.search(query).await?;

        Ok(chunks
            .iter()
            .map(|c| format!("[source: {}]\n{}", c.source, c.content))
            .collect::<Vec<_>>()
            .join("\n\n---\n\n"))
    }

    pub async fn list(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<KnowledgeChunk>, DomainError> {
        self.knowledge_repository.select_all(page, page_size).await
    }

    pub async fn find(&self, id: Uuid) -> Result<Option<KnowledgeChunk>, DomainError> {
        self.knowledge_repository.find_by_id(id).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, DomainError> {
        Ok(self.knowledge_repository.delete(id).await? > 0)
    }
}

fn split_into_chunks(text: &str, size: usize, overlap: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let step = size.saturating_sub(overlap).max(1);
    let mut chunks = Vec::new();
    let mut start = 0;

    while start < chars.len() {
        let end = (start + size).min(chars.len());
        let piece: String = chars[start..end].iter().collect();
        let trimmed = piece.trim();

        if !trimmed.is_empty() {
            chunks.push(trimmed.to_owned());
        }

        if end == chars.len() {
            break;
        }
        start += step;
    }

    chunks
}
