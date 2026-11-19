use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};

use anyhow::Context;
use async_trait::async_trait;
use serde_json::json;

use crate::{
    lsp_client::LspClient,
    tools::{Tool, ToolContext},
};

pub struct WriteTool {
    lsp_client: Option<Arc<Mutex<LspClient>>>,
}

impl WriteTool {
    pub fn new() -> Self {
        Self { lsp_client: None }
    }

    pub fn with_lsp(lsp_client: Arc<Mutex<LspClient>>) -> Self {
        Self {
            lsp_client: Some(lsp_client),
        }
    }
}

#[async_trait]
impl Tool for WriteTool {
    fn name(&self) -> &str {
        "Write"
    }

    fn schema(&self) -> serde_json::Value {
        json!(
            {
            "type": "function",
            "function": {
                "name": "Write",
                "description": "Write content to a file",
                "parameters": {
                "type": "object",
                "required": ["file_path", "content"],
                "properties": {
                    "file_path": {
                    "type": "string",
                    "description": "The path of the file to write to"
                    },
                    "content": {
                    "type": "string",
                    "description": "The content to write to the file"
                    }
                }
                }
            }
            }
        )
    }

    async fn execute(&self, input: serde_json::Value, _: &ToolContext) -> anyhow::Result<String> {
        let file_path = Path::new(
            input["file_path"]
                .as_str()
                .context("Failed to get the file path")?,
        );

        let content = input["content"]
            .as_str()
            .context("Failed to get the content.")?;

        fs::write(file_path, content)
            .with_context(|| format!("Failed to write to file:  {{{}}}", file_path.display()))?;

        if let Some(lsp_client) = &self.lsp_client {
            lsp_client
                .lock()
                .unwrap()
                .sync_file(&fs::canonicalize(file_path)?, content)?;
        }

        Ok("Content was written.".into())
    }
}
