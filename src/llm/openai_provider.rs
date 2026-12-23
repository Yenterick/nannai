use crate::domain::ports::llm_provider::{GenerateOptions, LlmProvider, LlmResponse, ToolCall};
use crate::domain::ports::tool_registry::ToolSpec;
use async_trait::async_trait;
use rig::completion::message::{CallId, ToolName};
use rig::completion::{
    AssistantContent, AssistantMessage, CompletionRequest, Message, ToolDefinition,
};
use rig::operation::Completion;
use rig::prelude::*;
use rig::providers::openai::OpenAIConfig;
use serde_json::Value;
use std::collections::HashMap;

const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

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

    fn to_rig_message(message: &Value) -> Option<Message> {
        let role = message["role"].as_str()?;
        let content = message["content"].as_str().unwrap_or_default();

        match role {
            "user" => Some(Message::user(content)),
            "assistant" => {
                let calls = message["tool_calls"].as_array();
                let Some(calls) = calls.filter(|c| !c.is_empty()) else {
                    return Some(Message::assistant(content));
                };

                let mut parts = Vec::new();
                if !content.is_empty() {
                    parts.push(AssistantContent::text(content));
                }
                for call in calls {
                    let name = ToolName::new(call["name"].as_str()?).ok()?;
                    parts.push(AssistantContent::tool_call(
                        call["id"].as_str().unwrap_or_default(),
                        name,
                        call["arguments"].clone(),
                    ));
                }
                Some(Message::Assistant(AssistantMessage::new(parts)))
            }
            "tool" => {
                let id = CallId::from_wire(message["tool_call_id"].as_str()?);
                let name = ToolName::new(message["name"].as_str()?).ok()?;
                Some(Message::tool_result(id, name, content))
            }
            _ => None,
        }
    }

    fn to_rig_tool(spec: &ToolSpec) -> Option<ToolDefinition> {
        let name = ToolName::new(spec.name.clone()).ok()?;
        Some(ToolDefinition::new(
            name,
            spec.description.clone(),
            spec.parameters.clone(),
        ))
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
        let mut rig_messages = messages.iter().filter_map(Self::to_rig_message);

        let first_msg = rig_messages
            .next()
            .ok_or_else(|| "no message to send".to_string())?;

        let mut request = CompletionRequest::new(first_msg)
            .preamble(system_prompt)
            .temperature(options.temperature)
            .max_tokens(options.max_tokens)
            .tools(tools.iter().filter_map(Self::to_rig_tool));

        for msg in rig_messages {
            request.chat_history.push(msg.into());
        }

        let response = tokio::time::timeout(REQUEST_TIMEOUT, self.model.call(request))
            .await
            .map_err(|_| format!("LLM request timed out after {}s", REQUEST_TIMEOUT.as_secs()))?
            .map_err(|e| e.to_string())?;

        let tool_calls = response
            .tool_calls()
            .map(|call| ToolCall {
                id: call.id.wire().into_owned(),
                name: call.function.name.to_string(),
                arguments: call.function.arguments_value(),
                thought_signature: None,
            })
            .collect();

        let text = response.text();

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
            content: (!text.is_empty()).then_some(text),
            tool_calls,
            model: Some(model),
            usage: if usage_map.is_empty() {
                None
            } else {
                Some(usage_map)
            },
            stop_reason: None,
            thinking: None,
        })
    }
}
