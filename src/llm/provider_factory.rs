use crate::config::Config;
use crate::domain::ports::LlmProvider;
use crate::llm::openai_provider::OpenAiProvider;
use std::sync::Arc;

pub fn create_llm_provider(cfg: &Config) -> Result<Arc<dyn LlmProvider>, String> {
    match cfg.provider.to_lowercase().as_str() {
        "openai" | "nvidia" => {
            let api_key = cfg
                .openai_api_key
                .clone()
                .ok_or("OPENAI_API_KEY is required for openai/nvidia provider")?;
            Ok(Arc::new(OpenAiProvider::new(
                api_key,
                cfg.openai_base_url.clone(),
                cfg.model.clone(),
                cfg.openai_reasoning_effort.clone(),
            )))
        }
        other => Err(format!("Unsupported LLM provider: {other}")),
    }
}
