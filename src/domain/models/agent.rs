use serde_json::json;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    infrastructure::langfuse::{GenerationRecord, LangfuseClient},
    domain::{
        error::DomainError,
        ports::{LlmProvider, llm_provider::GenerateOptions, tool::ToolRegistry},
        prompts::system_prompt::SYSTEM_PROMPT,
    },
};
use std::sync::Arc;

const MAX_AGENT_STEPS: usize = 8;

pub struct NannaiAgent {
    llm: Arc<dyn LlmProvider>,
    llm_configuration: GenerateOptions,
    langfuse: Option<Arc<LangfuseClient>>,
    memory_service: Arc<MemoryService>,
    tools: ToolRegistry,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        llm_configuration: GenerateOptions,
        langfuse: Option<Arc<LangfuseClient>>,
        memory_service: Arc<MemoryService>,
        tools: ToolRegistry,
    ) -> Self {
        Self {
            llm,
            llm_configuration,
            langfuse,
            memory_service,
            tools,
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

        let tool_specs = self.tools.specs();
        let mut response = String::new();
        let mut finished = false;

        for _ in 0..MAX_AGENT_STEPS {
            let start = chrono::Utc::now();
            let result = self
                .llm
                .generate(
                    SYSTEM_PROMPT,
                    &messages,
                    &tool_specs,
                    self.llm_configuration.clone(),
                )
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

            let text = llm_response.content.clone().unwrap_or_default();
            let output = if llm_response.has_tool_calls() {
                let calls: Vec<String> = llm_response
                    .tool_calls
                    .iter()
                    .map(|c| format!("{}({})", c.name, c.arguments))
                    .collect();
                format!("{text}\n[tool calls: {}]", calls.join(", "))
            } else {
                text.clone()
            };
            record(
                Some(output),
                None,
                llm_response.model.clone(),
                llm_response.usage.clone(),
            );

            if !llm_response.has_tool_calls() {
                response = text;
                finished = true;
                break;
            }

            messages.push(json!({
                "role": "assistant",
                "content": text,
                "tool_calls": llm_response.tool_calls,
            }));

            for call in &llm_response.tool_calls {
                let result = self
                    .tools
                    .execute(&call.name, call.arguments.clone())
                    .await
                    .unwrap_or_else(|e| format!("Error: {e}"));
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": call.id,
                    "name": call.name,
                    "content": result,
                }));
            }
        }

        if !finished {
            return Err("max agent steps reached without a final answer"
                .to_string()
                .into());
        }

        self.memory_service
            .append_message(session_id, "user", user_msg)
            .await?;
        self.memory_service
            .append_message(session_id, "assistant", &response)
            .await?;

        Ok(response)
    }
}
