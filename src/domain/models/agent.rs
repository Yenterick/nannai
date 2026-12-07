use serde_json::json;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    infrastructure::langfuse::{GenerationRecord, LangfuseClient},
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
    langfuse: Option<Arc<LangfuseClient>>,
    memory_service: Arc<MemoryService>,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        llm_configuration: GenerateOptions,
        langfuse: Option<Arc<LangfuseClient>>,
        memory_service: Arc<MemoryService>,
    ) -> Self {
        Self {
            llm,
            llm_configuration,
            langfuse,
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

        let start = chrono::Utc::now();
        let result = self
            .llm
            .generate(SYSTEM_PROMPT, &messages, self.llm_configuration.clone())
            .await;
        let end = chrono::Utc::now();

        let record = |output: Option<String>,
                      error: Option<String>,
                      model: Option<String>,
                      usage: Option<std::collections::HashMap<String, u32>>| {
            if let Some(lf) = &self.langfuse {
                lf.record(GenerationRecord {
                    session_id,
                    name: "nannai-chat",
                    model,
                    system_prompt: SYSTEM_PROMPT.to_string(),
                    messages: messages.clone(),
                    user_input: user_msg.to_string(),
                    output,
                    error,
                    usage,
                    temperature: self.llm_configuration.temperature,
                    max_tokens: self.llm_configuration.max_tokens,
                    start,
                    end,
                });
            }
        };

        let llm_response = match result {
            Ok(r) => r,
            Err(e) => {
                record(None, Some(e.clone()), None, None);
                return Err(e.into());
            }
        };

        let response = llm_response.content.clone().unwrap_or_default();
        record(
            Some(response.clone()),
            None,
            llm_response.model.clone(),
            llm_response.usage.clone(),
        );

        self.memory_service
            .append_message(session_id, "user", user_msg)
            .await?;
        self.memory_service
            .append_message(session_id, "assistant", &response)
            .await?;

        Ok(response)
    }
}
