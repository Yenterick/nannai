use serde_json::json;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    domain::{
        error::DomainError,
        ports::{LlmProvider, llm_provider::GenerateOptions},
        prompts::system_prompt::SYSTEM_PROMPT,
    },
};
use std::sync::Arc;

pub struct NannaiAgent {
    llm: Arc<dyn LlmProvider>,
    llm_configuration: GenerateOptions,
    memory_service: Arc<MemoryService>,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        llm_configuration: GenerateOptions,
        memory_service: Arc<MemoryService>,
    ) -> Self {
        Self {
            llm,
            llm_configuration,
            memory_service,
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

        messages.push(json!({ "role": "user", "content": user_msg }));

        let response = self
            .llm
            .generate(SYSTEM_PROMPT, &messages, self.llm_configuration.clone())
            .await?;

        let response = response.content.unwrap_or_default();

        self.memory_service
            .append_message(session_id, "user", user_msg)
            .await?;
        self.memory_service
            .append_message(session_id, "assistant", &response)
            .await?;

        Ok(response)
    }
}
