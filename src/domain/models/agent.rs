use serde_json::json;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    domain::{
        error::DomainError,
        ports::{LlmProvider, ToolRegistry, llm_provider::GenerateOptions},
        prompts::system_prompt::SYSTEM_PROMPT,
    },
};
use std::sync::Arc;

pub struct NannaiAgent {
    llm: Arc<dyn LlmProvider>,
    llm_configuration: GenerateOptions,
    memory_service: Arc<MemoryService>,
    tool_registry: Arc<dyn ToolRegistry>,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        llm_configuration: GenerateOptions,
        memory_service: Arc<MemoryService>,
        tool_registry: Arc<dyn ToolRegistry>,
    ) -> Self {
        Self {
            llm,
            llm_configuration,
            memory_service,
            tool_registry,
        }
    }

    pub async fn handle_input(
        &self,
        session_id: Uuid,
        user_msg: &str,
    ) -> Result<String, DomainError> {
        let mut messages = self
            .memory_service
            .get_recent_history(session_id, 20)
            .await?;

        self.memory_service
            .append_message(session_id, "user", user_msg)
            .await?;
        messages.push(json!({ "role": "user", "content": user_msg }));

        let tools = self.tool_registry.definitions();

        for _step in 0..8 {
            let response = self
                .llm
                .generate(
                    SYSTEM_PROMPT,
                    &messages,
                    &tools,
                    self.llm_configuration.clone(),
                )
                .await?;

            if response.has_tool_calls() {
                messages.push(json!({
                    "role": "assistant",
                    "content": response.content,
                    "tool_calls": response.tool_calls
                }));

                for call in response.tool_calls {
                    let result = self
                        .tool_registry
                        .execute(&call.name, &call.arguments)
                        .await
                        .unwrap_or_else(|e| format!("Error: {e}"));

                    messages.push(json!({
                        "role": "tool",
                        "tool_call_id": call.id,
                        "name": call.name,
                        "content": result
                    }));
                }

                continue;
            }

            let final_text = strip_speaker_label(&response.content.unwrap_or_default());

            self.memory_service
                .append_message(session_id, "assistant", &final_text)
                .await?;

            return Ok(final_text);
        }

        Err(DomainError::Internal(
            "Max agentic iterations reached".into(),
        ))
    }
}

fn strip_speaker_label(text: &str) -> String {
    let trimmed = text.trim_start();
    trimmed
        .strip_prefix("Nannai:")
        .map(str::trim_start)
        .unwrap_or(trimmed)
        .to_owned()
}
