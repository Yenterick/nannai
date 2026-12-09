use serde_json::json;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    infrastructure::langfuse::{GenerationRecord, LangfuseClient},
    domain::{
        error::DomainError,
        ports::{
            LlmProvider, ToolRegistry,
            llm_provider::{GenerateOptions, LlmResponse},
        },
        prompts::system_prompt::SYSTEM_PROMPT,
    },
};
use std::sync::Arc;

pub struct NannaiAgent {
    llm: Arc<dyn LlmProvider>,
    llm_configuration: GenerateOptions,
    langfuse: Option<Arc<LangfuseClient>>,
    memory_service: Arc<MemoryService>,
    tool_registry: Arc<dyn ToolRegistry>,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        llm_configuration: GenerateOptions,
        langfuse: Option<Arc<LangfuseClient>>,
        memory_service: Arc<MemoryService>,
        tool_registry: Arc<dyn ToolRegistry>,
    ) -> Self {
        Self {
            llm,
            llm_configuration,
            langfuse,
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
            let start = chrono::Utc::now();
            let result = self
                .llm
                .generate(
                    SYSTEM_PROMPT,
                    &messages,
                    &tools,
                    self.llm_configuration.clone(),
                )
                .await;
            let end = chrono::Utc::now();

            let output = result.as_ref().ok().map(|r| {
                let text = r.content.clone().unwrap_or_default();
                if !r.has_tool_calls() {
                    return text;
                }
                let calls: Vec<String> = r
                    .tool_calls
                    .iter()
                    .map(|c| format!("{}({})", c.name, c.arguments))
                    .collect();
                format!("{text}\n[tool calls: {}]", calls.join(", "))
            });
            self.trace(session_id, user_msg, &messages, &result, output, start, end);

            let response = result?;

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

    #[allow(clippy::too_many_arguments)]
    fn trace(
        &self,
        session_id: Uuid,
        user_msg: &str,
        messages: &[serde_json::Value],
        result: &Result<LlmResponse, String>,
        output: Option<String>,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) {
        let Some(lf) = &self.langfuse else {
            return;
        };
        let (model, usage, error) = match result {
            Ok(r) => (r.model.clone(), r.usage.clone(), None),
            Err(e) => (None, None, Some(e.clone())),
        };
        lf.record(GenerationRecord {
            session_id,
            name: "nannai-chat",
            model,
            system_prompt: SYSTEM_PROMPT.to_string(),
            messages: messages.to_vec(),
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
}

fn strip_speaker_label(text: &str) -> String {
    let trimmed = text.trim_start();
    trimmed
        .strip_prefix("Nannai:")
        .map(str::trim_start)
        .unwrap_or(trimmed)
        .to_owned()
}
