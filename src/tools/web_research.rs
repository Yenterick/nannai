use rig::tool::{Tool, ToolContext};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{application::services::web_service::WebService, domain::error::DomainError};

#[derive(Deserialize)]
pub struct AddArgs {
    query: String,
}

pub struct WebResearch {
    web_service: WebService,
}

impl WebResearch {
    pub fn new(web_service: WebService) -> Self {
        Self { web_service }
    }
}

impl Tool for WebResearch {
    const NAME: &'static str = "web_reserch";
    type Args = AddArgs;
    type Output = Value;
    type Error = DomainError;

    fn description(&self) -> String {
        "Search the live web using Tavily to gather up-to-date information, documentation, \
    news, or technical answers. Use this whenever the user asks about current events, external \
    libraries, APIs, or facts not stored locally on disk. Do NOT use this for reading local files \
    or running OS commands—use `file_manipulation`, `pdf_reader`, or `execute_process` instead. \
    Pass a concise, focused search query in `query`."
            .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "The search query to research on the web"
                }
            },
            "required": ["query"]
        })
    }

    async fn call(
        &self,
        _ctx: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        self.web_service.research_information(&args.query).await
    }
}
