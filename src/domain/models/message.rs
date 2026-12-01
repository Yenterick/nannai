use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

impl MessageRole {
    pub fn from(role: &str) -> Self {
        match role {
            "system" => Self::System,
            "user" => Self::User,
            "assistant" => Self::Assistant,
            "tool" => Self::Tool,
            _ => Self::System,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub chat_id: Uuid,
    pub turn_index: u32,
    pub role: MessageRole,
    pub content: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub tool_call_id: Option<String>,
    pub media: Vec<String>,
    pub sent_at: DateTime<Utc>,
}

impl Message {
    pub fn new(
        chat_id: Uuid,
        role: MessageRole,
        content: impl Into<String>,
    ) -> Message {
        Message {
            id: Uuid::new_v4(),
            chat_id,
            turn_index: 0,
            role,
            content: Some(content.into()),
            tool_calls: Vec::new(),
            tool_call_id: None,
            media: Vec::new(),
            sent_at: Utc::now(),
        }
    }
}
