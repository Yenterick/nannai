use reqwest::Client;
use serde_json::{Value, json};

use crate::domain::error::DomainError;

pub struct WebService {
    client: Client,
    api_key: String,
}

impl WebService {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            api_key: api_key.into(),
        }
    }

    pub async fn research_information(&self, query: &str) -> Result<Value, DomainError> {
        let payload = json!({
            "api_key": self.api_key,
            "query": query,
            "search_depth": "basic"
        });

        let response = self
            .client
            .post("https://api.tavily.com/search")
            .json(&payload)
            .send()
            .await
            .map_err(|e| DomainError::Internal(format!("Failed tavily search '{query}': {e}")))?
            .error_for_status()
            .map_err(|e| DomainError::Internal(format!("Tavily HTTP error for '{query}': {e}")))?;

        let parsed_json: Value = response
            .json()
            .await
            .map_err(|e| DomainError::Internal(format!("Failed parsing tavily JSON: {e}")))?;

        Ok(parsed_json)
    }
}
