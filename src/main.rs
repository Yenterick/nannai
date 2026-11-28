use config::Config;
use std::io;
use uuid::Uuid;

use crate::application::services::memory_service::MemoryService;
use crate::domain::models::agent::NannaiAgent;
use crate::domain::ports::cache::CachePort;
use crate::domain::ports::llm_provider::GenerateOptions;
use crate::infraestructure::redis_cache::RedisConnection;
use std::sync::Arc;
use std::time::Duration;

pub mod application;
pub mod config;
pub mod domain;
pub mod infraestructure;
pub mod llm;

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

    let nannai_agent = NannaiAgent::new(
        llm.clone(),
        GenerateOptions {
            temperature: Some(cfg.temperature),
            max_tokens: Some(cfg.max_tokens),
        },
        memory_service,
    );

    let mut input = String::new();

    loop {
        println!("Insert your message (or '/exit' to exit): ");
        input.clear();
        io::stdin().read_line(&mut input)?;
        let msg = input.trim();
        if msg == "/exit" {
            break;
        }

        let response = nannai_agent.handle_input(Uuid::nil(), msg).await?;

        println!("\nNannai: {}\n", response);
    }

    Ok(())
}
