use crate::domain::ports::llm_provider::{GenerateOptions, LlmProvider, LlmResponse};
use async_trait::async_trait;
use rig::completion::{CompletionRequest, Message};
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
        options: GenerateOptions,
    ) -> Result<LlmResponse, String> {
        let mut rig_messages = messages.iter().filter_map(|m| {
            let role = m["role"].as_str()?;
            let content = m["content"].as_str()?;
            match role {
                "user" => Some(Message::user(content)),
                "assistant" => Some(Message::assistant(content)),
                _ => None,
            }
        });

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

        let response = self.model.call(request).await.map_err(|e| e.to_string())?;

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
            tool_calls: vec![],
            model: Some(model),
            usage: if usage_map.is_empty() { None } else { Some(usage_map) },
            stop_reason: None,
            thinking: None,
        })
    }
}
