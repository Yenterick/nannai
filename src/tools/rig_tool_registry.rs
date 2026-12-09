use async_trait::async_trait;
use rig::tool::{ToolContext, ToolSet};
use serde_json::Value;

use crate::domain::ports::tool_registry::{ToolRegistry, ToolSpec};

pub struct RigToolRegistry {
    tools: ToolSet,
}

impl RigToolRegistry {
    pub fn new(tools: ToolSet) -> Self {
        Self { tools }
    }
}

#[async_trait]
impl ToolRegistry for RigToolRegistry {
    fn definitions(&self) -> Vec<ToolSpec> {
        self.tools
            .tool_definitions()
            .iter()
            .map(|def| ToolSpec {
                name: def.name.to_string(),
                description: def.description.clone(),
                parameters: def.parameters.clone(),
            })
            .collect()
    }

    async fn execute(&self, name: &str, arguments: &Value) -> Result<String, String> {
        let mut context = ToolContext::new();
        let result = self
            .tools
            .execute(name, arguments.to_string(), &mut context)
            .await;

        match result.into_result() {
            Ok(output) => Ok(output
                .as_text()
                .map(str::to_owned)
                .unwrap_or_else(|| serde_json::to_string(&output).unwrap_or_default())),
            Err(err) => Err(err
                .model_feedback()
                .unwrap_or_else(|| err.message())
                .to_owned()),
        }
    }
}
