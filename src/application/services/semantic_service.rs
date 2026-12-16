use std::sync::Arc;

use crate::domain::{error::DomainError, models::semantic_memory::SemanticMemory, ports::repositories::semantic_repository::SemanticRepository};

pub struct SemanticService {
    pub semantic_repository: Arc<dyn SemanticRepository>,
}

impl SemanticService {
    pub fn new(semantic_repository: Arc<dyn SemanticRepository>) -> Self {
        Self {
            semantic_repository,
        }
    }

    pub async fn append_memory(
        &self,
        content: &str
    ) -> Result<SemanticMemory, DomainError> 
}



