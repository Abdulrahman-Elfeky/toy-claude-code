use std::{any::Any, collections::HashMap, sync::Arc};

use anyhow::Context;
use async_openai::{Client, config::OpenAIConfig};
use async_trait::async_trait;
use serde_json::Value;

pub mod bash;
pub mod lsp;
pub mod read;
pub mod skill;
pub mod write;

#[async_trait]
pub trait Tool: Any + Send + Sync + 'static {
    fn name(&self) -> &str;
    fn schema(&self) -> Value;
    async fn execute(&self, input: Value, ctx: &ToolContext) -> anyhow::Result<String>;
}

pub struct ToolContext {
    pub client: Arc<Client<OpenAIConfig>>,
    pub registry: Arc<ToolRegistry>,
}

pub struct ToolRegistry {
    pub tools: HashMap<String, Arc<dyn Tool + Send + Sync + 'static>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }
    pub fn register(&mut self, tool: Arc<dyn Tool>) {
        self.tools.insert(tool.name().into(), tool);
    }

    pub fn schemas(&self) -> Vec<Value> {
        self.tools.values().map(|tool| tool.schema()).collect()
    }

    pub async fn execute(
        &self,
        name: &str,
        input: Value,
        ctx: &ToolContext,
    ) -> anyhow::Result<String> {
        self.tools
            .get(name)
            .with_context(|| format!("Cannot find {name} tool"))?
            .execute(input, &ctx)
            .await
            .with_context(|| format!("Failed to execute {name} tool"))
    }
}
