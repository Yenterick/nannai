use crate::domain::ports::llm_provider::{GenerateOptions, LlmProvider, LlmResponse};
use async_trait::async_trait;
use rig::completion::{CompletionRequest, Message};
use rig::operation::Completion;
use rig::prelude::*;
use rig::providers::openai::OpenAIConfig;
use serde_json::Value;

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
        let prompt = messages
            .last()
            .and_then(|m| m["content"].as_str())
            .ok_or("no message to send")?;

        let request = CompletionRequest::new(Message::user(prompt))
            .preamble(system_prompt)
            .temperature(options.temperature)
            .max_tokens(options.max_tokens);

        let response = self.model.call(request).await.map_err(|e| e.to_string())?;

        Ok(LlmResponse {
            content: Some(response.text()),
            tool_calls: vec![],
            model: None,
            usage: None,
            stop_reason: None,
            thinking: None,
        })
    }
}
