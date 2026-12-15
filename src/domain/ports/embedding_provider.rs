use async_trait::async_trait;

use crate::domain::error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddingPurpose {
    Document,
    Query,
}

#[async_trait]
pub trait EmbeddingProvider: Send + Sync {
    async fn embed_texts(
        &self,
        texts: Vec<String>,
        purpose: EmbeddingPurpose,
    ) -> Result<Vec<Vec<f32>>, DomainError>;

    async fn embed_text(
        &self,
        text: &str,
        purpose: EmbeddingPurpose,
    ) -> Result<Vec<f32>, DomainError> {
        self.embed_texts(vec![text.to_owned()], purpose)
            .await?
            .pop()
            .ok_or_else(|| DomainError::Internal("embedding provider returned no vectors".into()))
    }
}
