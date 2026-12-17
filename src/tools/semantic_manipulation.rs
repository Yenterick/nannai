use rig::prelude::*;
use rig::tool::ToolContext;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::application::services::semantic_service::SemanticService;
use crate::domain::error::DomainError;
use crate::domain::models::semantic_memory::SemanticMemory;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    AppendMemory,
    FetchMemories,
    DeleteMemory,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "action", content = "data", rename_all = "snake_case")]
pub enum SemanticManipulationOutput {
    Appended(SemanticMemory),
    Fetched(Vec<SemanticMemory>),
    Deleted(usize),
}

#[derive(Deserialize)]
pub struct SemanticManipulationArgs {
    action: Action,
    content: Option<String>,
    page_size: Option<usize>,
    page: Option<usize>,
    id: Option<Uuid>,
}

pub struct SemanticManipulation {
    semantic_service: SemanticService,
}

impl SemanticManipulation {
    pub fn new(semantic_service: SemanticService) -> Self {
        Self { semantic_service }
    }
}

impl Tool for SemanticManipulation {
    const NAME: &'static str = "semantic_manipulation";
    type Args = SemanticManipulationArgs;
    type Output = SemanticManipulationOutput;
    type Error = DomainError;

    fn description(&self) -> String {
        "Manages Nannai's persistent semantic memory store. Use this tool to save important facts, user preferences, or context for future conversations (append_memory), retrieve stored memories with pagination (fetch_memories), or permanently remove an outdated memory by its UUID (delete_memory).".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["append_memory", "fetch_memories", "delete_memory"],
                    "description": "The operation to perform on the semantic memory store."
                },
                "content": {
                    "type": "string",
                    "description": "The text content to store as a new memory. Required when action is 'append_memory'."
                },
                "page": {
                    "type": "integer",
                    "minimum": 1,
                    "description": "The page number to retrieve (1-indexed). Used when action is 'fetch_memories'."
                },
                "page_size": {
                    "type": "integer",
                    "minimum": 1,
                    "description": "The maximum number of memories to return per page. Used when action is 'fetch_memories'."
                },
                "id": {
                    "type": "string",
                    "format": "uuid",
                    "description": "The UUID of the memory entry to remove. Required when action is 'delete_memory'."
                }
            },
            "required": ["action"],
            "additionalProperties": false
        })
    }

    async fn call(
        &self,
        _ctx: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        match args.action {
            Action::AppendMemory => {
                let memory = self
                    .semantic_service
                    .append_memory(&args.content.unwrap_or_default())
                    .await?;
                Ok(SemanticManipulationOutput::Appended(memory))
            }
            Action::FetchMemories => {
                let memories = self
                    .semantic_service
                    .fetch_memories(
                        args.page.unwrap_or_default(),
                        args.page_size.unwrap_or_default(),
                    )
                    .await?;
                Ok(SemanticManipulationOutput::Fetched(memories))
            }
            Action::DeleteMemory => {
                let deleted = self
                    .semantic_service
                    .delete_memory(args.id.unwrap_or_default())
                    .await?;
                Ok(SemanticManipulationOutput::Deleted(deleted))
            }
        }
    }
}
