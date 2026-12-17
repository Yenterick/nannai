use std::sync::Arc;

use uuid::Uuid;

use crate::domain::{
    error::DomainError, models::semantic_memory::SemanticMemory,
    ports::repositories::semantic_repository::SemanticRepository,
};

pub struct SemanticService {
    pub semantic_repository: Arc<dyn SemanticRepository>,
}

impl SemanticService {
    pub fn new(semantic_repository: Arc<dyn SemanticRepository>) -> Self {
        Self {
            semantic_repository,
        }
    }

    pub async fn append_memory(&self, content: &str) -> Result<SemanticMemory, DomainError> {
        self.semantic_repository
            .create(SemanticMemory::new(content.to_owned()))
            .await
            .map_err(|e| {
                DomainError::Internal(format!("Failed to append the memory {content}: {e}"))
            })
    }

    pub async fn fetch_memories(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<SemanticMemory>, DomainError> {
        self.semantic_repository
            .select_all(page, page_size)
            .await
            .map_err(|e| DomainError::Internal(format!("Failed to load the memories: {e}")))
    }

    pub async fn delete_memory(&self, id: Uuid) -> Result<usize, DomainError> {
        self.semantic_repository
            .delete(id)
            .await
            .map_err(|e| DomainError::Internal(format!("Failed to delete the memory {id}: {e}")))
    }
}
