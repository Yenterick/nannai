use config::Config;
use serde_json::json;
use std::io;

use crate::domain::ports::llm_provider::GenerateOptions;
use crate::domain::prompts::system_prompt::SYSTEM_PROMPT;

pub mod config;
pub mod domain;
pub mod llm;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load()?;
    let llm = llm::provider_factory::create_llm_provider(&config)?;

    let mut input = String::new();

    loop {
        println!("Insert your message (or '/exit' to exit): ");
        input.clear();
        io::stdin().read_line(&mut input)?;
        let msg = input.trim();
        if msg == "/exit" {
            break;
        }

        let response = llm
            .generate(
                SYSTEM_PROMPT,
                &[json!({ "role": "user", "content": msg })],
                GenerateOptions {
                    temperature: Some(config.temperature),
                    max_tokens: Some(config.max_tokens),
                },
            )
            .await?;

        println!("{}", response.content.unwrap_or_default());
    }

    Ok(())
}
