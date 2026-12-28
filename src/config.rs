use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub route: String,

    pub provider: String,
    pub model: String,
    pub max_tokens: u64,
    pub temperature: f64,
    pub max_agent_steps: usize,
    pub openai_reasoning_effort: Option<String>,

    pub embedding_provider: String,
    pub embedding_model: String,
    pub embedding_dimensions: usize,

    pub anthropic_api_key: Option<String>,
    pub gemini_api_key: Option<String>,
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,

    pub database_url: String,
    pub redis_url: String,
    pub mongo_url: String,
    pub mongo_database: String,
    pub session_ttl_secs: u64,

    pub langfuse_host: String,
    pub langfuse_public_key: Option<String>,
    pub langfuse_secret_key: Option<String>,

    pub tavily_api_key: Option<String>,
}

impl Config {
    pub fn load(route: String) -> Result<Self, String> {
        match dotenvy::dotenv() {
            Ok(_) => {}
            Err(e) if e.not_found() => {}
            Err(e) => return Err(format!("failed to parse .env: {e}")),
        }

        Ok(Self {
            route,

            provider: env::var("PROVIDER").unwrap_or_else(|_| "openai".to_string()),
            model: env::var("MODEL").map_err(|_| "MODEL must be set in .env".to_string())?,
            max_tokens: env::var("MAX_TOKENS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(4096),
            temperature: env::var("TEMPERATURE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.2),
            max_agent_steps: non_empty_env("MAX_AGENT_STEPS")
                .and_then(|v| v.parse().ok())
                .unwrap_or(25),
            openai_reasoning_effort: non_empty_env("OPENAI_REASONING_EFFORT"),

            embedding_provider: non_empty_env("EMBEDDING_PROVIDER")
                .unwrap_or_else(|| "openai".to_string()),
            embedding_model: non_empty_env("EMBEDDING_MODEL")
                .unwrap_or_else(|| "text-embedding-3-small".to_string()),
            embedding_dimensions: non_empty_env("EMBEDDING_DIMENSIONS")
                .and_then(|v| v.parse().ok())
                .unwrap_or(1536),

            anthropic_api_key: non_empty_env("ANTHROPIC_API_KEY"),
            gemini_api_key: non_empty_env("GEMINI_API_KEY"),
            openai_api_key: non_empty_env("OPENAI_API_KEY"),
            openai_base_url: non_empty_env("OPENAI_BASE_URL"),

            database_url: env::var("DATABASE_URL")
                .map_err(|_| "DATABASE_URL must be set in .env".to_string())?,
            redis_url: env::var("REDIS_URL")
                .map_err(|_| "REDIS_URL must be set in .env".to_string())?,
            mongo_url: env::var("MONGO_URL")
                .map_err(|_| "MONGO_URL must be set in .env".to_string())?,
            mongo_database: non_empty_env("MONGO_DATABASE").unwrap_or_else(|| "nannai".to_string()),
            session_ttl_secs: env::var("SESSION_TTL_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3600),

            langfuse_host: env::var("LANGFUSE_HOST")
                .unwrap_or_else(|_| "https://api.langfuse.com".to_string()),
            langfuse_public_key: non_empty_env("LANGFUSE_PUBLIC_KEY"),
            langfuse_secret_key: non_empty_env("LANGFUSE_SECRET_KEY"),

            tavily_api_key: non_empty_env("TAVILY_API_KEY"),
        })
    }
}

fn non_empty_env(key: &str) -> Option<String> {
    env::var(key).ok().filter(|v| !v.trim().is_empty())
}
