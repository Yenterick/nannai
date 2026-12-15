use chrono::{DateTime, Utc};
use rig::Embed;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Embed, Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeChunk {
    pub id: Uuid,
    pub source: String,
    pub content: String,
    #[embed]
    pub embedding: Vec<f32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl KnowledgeChunk {
    pub fn new(source: String, content: String, embedding: Vec<f32>) -> Self {
        Self {
            id: Uuid::new_v4(),
            source,
            content,
            embedding,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}
