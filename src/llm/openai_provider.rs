use crate::domain::ports::llm_provider::{GenerateOptions, LlmProvider, LlmResponse, ToolCall};
use crate::domain::ports::tool::ToolSpec;
use async_trait::async_trait;
use rig::completion::{CompletionRequest, Message, ToolDefinition};
use rig::message::{
    AssistantContent, AssistantMessage, CallId, ToolName, ToolResult, ToolResultContent,
};
use rig::operation::Completion;
use rig::prelude::*;
use rig::providers::openai::OpenAIConfig;
use serde_json::Value;
use std::collections::HashMap;

pub struct OpenAiProvider {
    model: DynModel<Completion>,
}

impl OpenAiProvider {
    pub fn new(
        api_key: String,
        base_url: Option<String>,
        model: String,
        _reasoning_effort: Option<String>,
    ) -> Self {
        let mut config = OpenAIConfig::new(api_key);
        if let Some(url) = base_url {
            config = config.with_base_url(url);
        }
        Self {
            model: config.client().chat(model).erase(),
        }
    }
}

#[async_trait]
impl LlmProvider for OpenAiProvider {
    async fn generate(
        &self,
        system_prompt: &str,
        messages: &[Value],
        tools: &[ToolSpec],
        options: GenerateOptions,
    ) -> Result<LlmResponse, String> {
        let mut rig_messages: Vec<Message> = Vec::new();
        let mut pending_results: Vec<ToolResult> = Vec::new();
        for m in messages {
            let Some(role) = m["role"].as_str() else { continue };
            if role != "tool" && !pending_results.is_empty() {
                rig_messages.push(Message::tool_results(std::mem::take(&mut pending_results)));
            }
            match role {
                "user" => {
                    if let Some(c) = m["content"].as_str() {
                        rig_messages.push(Message::user(c));
                    }
                }
                "assistant" => {
                    let mut content = Vec::new();
                    if let Some(c) = m["content"].as_str().filter(|c| !c.is_empty()) {
                        content.push(AssistantContent::text(c));
                    }
                    for tc in m["tool_calls"].as_array().into_iter().flatten() {
                        let (Some(id), Some(name)) = (tc["id"].as_str(), tc["name"].as_str()) else {
                            continue;
                        };
                        let Ok(name) = ToolName::new(name) else { continue };
                        content.push(AssistantContent::tool_call(id, name, tc["arguments"].clone()));
                    }
                    if !content.is_empty() {
                        rig_messages.push(Message::Assistant(AssistantMessage::new(content)));
                    }
                }
                "tool" => {
                    let (Some(id), Some(name)) =
                        (m["tool_call_id"].as_str(), m["name"].as_str())
                    else {
                        continue;
                    };
                    let Ok(name) = ToolName::new(name) else { continue };
                    let text = m["content"].as_str().unwrap_or_default();
                    pending_results.push(ToolResult {
                        call: CallId::from_wire(id),
                        name,
                        content: vec![ToolResultContent::text(text)],
                        is_error: false,
                    });
                }
                _ => {}
            }
        }
        if !pending_results.is_empty() {
            rig_messages.push(Message::tool_results(pending_results));
        }

        let mut rig_messages = rig_messages.into_iter();
        let first_msg = rig_messages
            .next()
            .ok_or_else(|| "no message to send".to_string())?;

        let mut request = CompletionRequest::new(first_msg)
            .preamble(system_prompt)
            .temperature(options.temperature)
            .max_tokens(options.max_tokens);

        for msg in rig_messages {
            request.chat_history.push(msg.into());
        }

        for t in tools {
            let name = ToolName::new(t.name.clone()).map_err(|e| e.to_string())?;
            request
                .tools
                .push(ToolDefinition::new(name, t.description.clone(), t.parameters.clone()).into());
        }

        let response = self.model.call(request).await.map_err(|e| e.to_string())?;

        let tool_calls: Vec<ToolCall> = response
            .choice
            .iter()
            .filter_map(AssistantContent::as_tool_call)
            .map(|c| ToolCall {
                id: c.id.to_string(),
                name: c.function.name.as_str().to_string(),
                arguments: Value::Object(c.function.arguments.clone()),
                thought_signature: None,
            })
            .collect();

        let usage = &response.usage;
        let mut usage_map = HashMap::new();
        if let Some(n) = usage.input_tokens {
            usage_map.insert("input_tokens".to_string(), n as u32);
        }
        if let Some(n) = usage.output_tokens {
            usage_map.insert("output_tokens".to_string(), n as u32);
        }
        if let Some(n) = usage.total_tokens {
            usage_map.insert("total_tokens".to_string(), n as u32);
        }
        let model = response
            .origin
            .response_model
            .clone()
            .unwrap_or_else(|| response.origin.model.clone());

        Ok(LlmResponse {
            content: Some(response.text()),
            tool_calls,
            model: Some(model),
            usage: if usage_map.is_empty() { None } else { Some(usage_map) },
            stop_reason: None,
            thinking: None,
        })
    }
}
