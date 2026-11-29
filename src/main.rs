use color_eyre::eyre::Result;
use config::Config;

use crate::application::services::memory_service::MemoryService;
use crate::domain::models::agent::NannaiAgent;
use crate::domain::ports::cache::CachePort;
use crate::domain::ports::llm_provider::GenerateOptions;
use crate::infrastructure::redis_cache::RedisConnection;
use crate::presentation::app;
use std::sync::Arc;
use std::time::Duration;

pub mod application;
pub mod config;
pub mod domain;
pub mod infrastructure;
pub mod schema;
pub mod llm;
pub mod presentation;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = Config::load()?;
    let llm = llm::provider_factory::create_llm_provider(&cfg)?;
    let redis_conn = RedisConnection::new(&cfg.redis_url)?;
    let redis_cache: Arc<dyn CachePort> = Arc::new(redis_conn);
    let memory_service = Arc::new(MemoryService::new(
        redis_cache,
        Duration::from_secs(cfg.session_ttl_secs),
    ));

    let nannai_agent = Arc::new(NannaiAgent::new(
        llm.clone(),
        GenerateOptions {
            temperature: Some(cfg.temperature),
            max_tokens: Some(cfg.max_tokens),
        },
        memory_service,
    ));

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = app::run(terminal, nannai_agent).await;
    ratatui::restore();

    result
}
