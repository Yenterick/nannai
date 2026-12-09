use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    infrastructure::langfuse::{
        GenerationRecord, LangfuseClient, LangfuseEvent, ToolSpanRecord, TraceRecord,
    },
    domain::{
        error::DomainError,
        ports::{
            LlmProvider, ToolRegistry,
            tool_registry::ToolSpec,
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
        let trace_id = Uuid::new_v4();
        let trace_start = Utc::now();
        let result = self.run(trace_id, session_id, user_msg).await;

        match &result {
            Ok(text) => self.record_trace(
                trace_id,
                session_id,
                user_msg,
                trace_start,
                Some(text.clone()),
                None,
            ),
            Err(e) => self.record_trace(
                trace_id,
                session_id,
                user_msg,
                trace_start,
                None,
                Some(e.to_string()),
            ),
        }

        result
    }

    async fn run(
        &self,
        trace_id: Uuid,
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

        for step in 1..=8 {
            let start = Utc::now();
            let result = self
                .llm
                .generate(
                    SYSTEM_PROMPT,
                    &messages,
                    &tools,
                    self.llm_configuration.clone(),
                )
                .await;
            let end = Utc::now();

            self.record_generation(trace_id, step, &messages, &tools, &result, start, end);

            let response = result?;

            if response.has_tool_calls() {
                messages.push(json!({
                    "role": "assistant",
                    "content": response.content,
                    "tool_calls": response.tool_calls
                }));

                for call in response.tool_calls {
                    let start = Utc::now();
                    let result = self
                        .tool_registry
                        .execute(&call.name, &call.arguments)
                        .await;
                    let end = Utc::now();

                    self.record_tool_span(trace_id, &call.name, &call.arguments, &result, start, end);

                    let result = result.unwrap_or_else(|e| format!("Error: {e}"));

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

    fn record_trace(
        &self,
        id: Uuid,
        session_id: Uuid,
        user_msg: &str,
        start: DateTime<Utc>,
        output: Option<String>,
        error: Option<String>,
    ) {
        let Some(lf) = &self.langfuse else {
            return;
        };
        lf.record(LangfuseEvent::Trace(TraceRecord {
            id,
            session_id,
            name: "nannai-chat",
            input: user_msg.to_string(),
            output,
            error,
            start,
        }));
    }

    #[allow(clippy::too_many_arguments)]
    fn record_generation(
        &self,
        trace_id: Uuid,
        step: usize,
        messages: &[Value],
        tools: &[ToolSpec],
        result: &Result<LlmResponse, String>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) {
        let Some(lf) = &self.langfuse else {
            return;
        };
        let (model, usage, output, error) = match result {
            Ok(r) => (
                r.model.clone(),
                r.usage.clone(),
                Some(json!({
                    "role": "assistant",
                    "content": r.content,
                    "tool_calls": r.tool_calls,
                })),
                None,
            ),
            Err(e) => (None, None, None, Some(e.clone())),
        };
        lf.record(LangfuseEvent::Generation(GenerationRecord {
            trace_id,
            name: format!("llm-step-{step}"),
            model,
            system_prompt: SYSTEM_PROMPT.to_string(),
            messages: messages.to_vec(),
            tools: tools.iter().map(|t| t.name.clone()).collect(),
            output,
            error,
            usage,
            temperature: self.llm_configuration.temperature,
            max_tokens: self.llm_configuration.max_tokens,
            start,
            end,
        }));
    }

    fn record_tool_span(
        &self,
        trace_id: Uuid,
        name: &str,
        arguments: &Value,
        result: &Result<String, String>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) {
        let Some(lf) = &self.langfuse else {
            return;
        };
        let (output, error) = match result {
            Ok(out) => (Some(out.clone()), None),
            Err(e) => (None, Some(e.clone())),
        };
        lf.record(LangfuseEvent::ToolSpan(ToolSpanRecord {
            trace_id,
            name: format!("tool:{name}"),
            input: arguments.clone(),
            output,
            error,
            start,
            end,
        }));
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
