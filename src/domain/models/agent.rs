use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    domain::{
        error::DomainError,
        ports::{
            LlmProvider, ToolRegistry,
            llm_provider::{GenerateOptions, LlmResponse},
            tool_registry::ToolSpec,
        },
        prompts::system_prompt::SYSTEM_PROMPT,
    },
    infrastructure::langfuse::{
        GenerationRecord, LangfuseClient, LangfuseEvent, ToolSpanRecord, TraceRecord,
    },
};
use std::sync::Arc;

pub struct NannaiAgent {
    llm: Arc<dyn LlmProvider>,
    llm_configuration: GenerateOptions,
    langfuse: Option<Arc<LangfuseClient>>,
    memory_service: Arc<MemoryService>,
    tool_registry: Arc<dyn ToolRegistry>,
    system_prompt: String,
    max_steps: usize,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        llm_configuration: GenerateOptions,
        langfuse: Option<Arc<LangfuseClient>>,
        memory_service: Arc<MemoryService>,
        tool_registry: Arc<dyn ToolRegistry>,
        max_steps: usize,
    ) -> Self {
        Self {
            llm,
            llm_configuration,
            langfuse,
            memory_service,
            tool_registry,
            system_prompt: build_system_prompt(),
            max_steps: max_steps.max(1),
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

        for step in 1..=self.max_steps {
            let start = Utc::now();
            let result = self
                .llm
                .generate(
                    &self.system_prompt,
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

                    self.record_tool_span(
                        trace_id,
                        &call.name,
                        &call.arguments,
                        &result,
                        start,
                        end,
                    );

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

        // Step budget exhausted: ask for a final answer without tools so the user
        // gets a summary of what was done instead of a bare error.
        messages.push(json!({
            "role": "user",
            "content": "[system] Tool step limit reached. Do not call any more tools. \
                Summarize what you accomplished so far and what is still pending."
        }));

        let step = self.max_steps + 1;
        let start = Utc::now();
        let result = self
            .llm
            .generate(
                &self.system_prompt,
                &messages,
                &[],
                self.llm_configuration.clone(),
            )
            .await;
        let end = Utc::now();
        self.record_generation(trace_id, step, &messages, &[], &result, start, end);

        let final_text = result
            .ok()
            .and_then(|r| r.content)
            .map(|text| strip_speaker_label(&text))
            .filter(|text| !text.is_empty())
            .ok_or_else(|| {
                DomainError::Internal(format!(
                    "Max agentic iterations reached ({})",
                    self.max_steps
                ))
            })?;

        self.memory_service
            .append_message(session_id, "assistant", &final_text)
            .await?;

        Ok(final_text)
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
            system_prompt: self.system_prompt.clone(),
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

fn build_system_prompt() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "unknown".to_string());
    let user = std::env::var("USER").unwrap_or_else(|_| "unknown".to_string());
    let cwd = std::env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    format!(
        "{SYSTEM_PROMPT}\n## Environment\n\
        - OS: {}\n\
        - User: {user}\n\
        - Home directory: {home}\n\
        - Working directory: {cwd}\n\
        - Always use real absolute paths based on the home directory above. Never invent paths like \
        `/home/user/...` or `/Users/...`; if you don't know where a file is, locate it first with \
        `execute_process` (e.g. `find {home} -iname \"*.pdf\"`).\n",
        std::env::consts::OS
    )
}

fn strip_speaker_label(text: &str) -> String {
    let trimmed = text.trim_start();
    trimmed
        .strip_prefix("Nannai:")
        .map(str::trim_start)
        .unwrap_or(trimmed)
        .to_owned()
}
