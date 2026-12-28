use color_eyre::eyre::Result;
use config::Config;
use rig::tool::ToolSet;

use crate::application::services::binary_service::BinaryService;
use crate::application::services::file_service::FileService;
use crate::application::services::knowledge_service::KnowledgeService;
use crate::application::services::memory_service::MemoryService;
use crate::application::services::pdf_service::PdfService;
use crate::application::services::semantic_service::SemanticService;
use crate::application::services::web_service::WebService;
use crate::domain::models::agent::NannaiAgent;
use crate::domain::ports::ToolRegistry;
use crate::domain::ports::cache::CachePort;
use crate::domain::ports::llm_provider::GenerateOptions;
use crate::domain::ports::repositories::chat_repository::ChatRepository;
use crate::domain::ports::repositories::knowledge_repository::KnowledgeRepository;
use crate::domain::ports::repositories::message_repository::MessageRepository;
use crate::domain::ports::repositories::semantic_repository::SemanticRepository;
use crate::infrastructure::langfuse::LangfuseClient;
use crate::infrastructure::persistence::mongo::pool::create_mongo_pool;
use crate::infrastructure::persistence::mongo::repositories::message_repository::MongoMessageRepository;
use crate::infrastructure::persistence::postgres::pool::create_pg_pool;
use crate::infrastructure::persistence::postgres::repositories::chat_repository::PostgresChatRepository;
use crate::infrastructure::persistence::postgres::repositories::knowledge_repository::PostgresKnowledgeRepository;
use crate::infrastructure::persistence::postgres::repositories::semantic_repository::PostgresSemanticRepository;
use crate::infrastructure::redis_cache::RedisConnection;
use crate::presentation::app;
use crate::tools::execute_process::ExecuteProcess;
use crate::tools::file_manipulation::FileManipulation;
use crate::tools::knowledge_base::KnowledgeBase;
use crate::tools::pdf_reader::PdfReader;
use crate::tools::rig_tool_registry::RigToolRegistry;
use crate::tools::semantic_manipulation::SemanticManipulation;
use crate::tools::web_research::WebResearch;
use std::env;
use std::sync::Arc;
use std::time::Duration;

pub mod application;
pub mod components;
pub mod config;
pub mod domain;
pub mod infrastructure;
pub mod llm;
pub mod presentation;
pub mod schema;
pub mod tools;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let route: String = env::current_dir()
        .ok()
        .or_else(env::home_dir)
        .ok_or("could not determine the current or home directory")?
        .into_string()
        .ok()
        .unwrap_or_default();

    let cfg = Config::load(route)?;
    let langfuse = LangfuseClient::from_config(&cfg);

    let redis_conn = RedisConnection::new(&cfg.redis_url)?;
    let redis_cache: Arc<dyn CachePort> = Arc::new(redis_conn);

    let pg_pool = create_pg_pool(&cfg.database_url, 10).await?;
    let chat_repository: Arc<dyn ChatRepository> =
        Arc::new(PostgresChatRepository::new(pg_pool.clone()));
    let knowledge_repository: Arc<dyn KnowledgeRepository> =
        Arc::new(PostgresKnowledgeRepository::new(pg_pool.clone()));

    let embedding_provider = llm::provider_factory::create_embedding_provider(&cfg)?;
    let knowledge_service = Arc::new(KnowledgeService::new(
        embedding_provider,
        knowledge_repository,
    ));

    let (_, mongo_database) = create_mongo_pool(&cfg.mongo_url, &cfg.mongo_database, 10).await?;
    let mongo_message_repository = MongoMessageRepository::new(&mongo_database);
    mongo_message_repository.ensure_indexes().await?;
    let message_repository: Arc<dyn MessageRepository> = Arc::new(mongo_message_repository);

    let semantic_repository: Arc<dyn SemanticRepository> =
        Arc::new(PostgresSemanticRepository::new(pg_pool));

    let memory_service = Arc::new(MemoryService::new(
        redis_cache,
        chat_repository,
        message_repository,
        Duration::from_secs(cfg.session_ttl_secs),
    ));

    let mut tools = ToolSet::default();
    tools.add_tool(ExecuteProcess::new(BinaryService::default()));
    tools.add_tool(FileManipulation::new(FileService::default()));
    tools.add_tool(PdfReader::new(PdfService::default()));
    tools.add_tool(KnowledgeBase::new(PdfService::default(), knowledge_service));
    tools.add_tool(WebResearch::new(WebService::new(
        cfg.tavily_api_key.clone().unwrap_or_default(),
    )));
    tools.add_tool(SemanticManipulation::new(SemanticService::new(
        semantic_repository,
    )));
    let tool_registry: Arc<dyn ToolRegistry> = Arc::new(RigToolRegistry::new(tools));

    let llm = llm::provider_factory::create_llm_provider(&cfg)?;

    let nannai_agent = Arc::new(NannaiAgent::new(
        llm.clone(),
        GenerateOptions {
            temperature: Some(cfg.temperature),
            max_tokens: Some(cfg.max_tokens),
        },
        langfuse,
        memory_service.clone(),
        tool_registry,
        cfg.max_agent_steps,
    ));

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = app::run(terminal, nannai_agent, memory_service, cfg).await;
    ratatui::restore();

    result
}
