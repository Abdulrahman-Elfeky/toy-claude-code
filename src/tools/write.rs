use std::fs;

use anyhow::Context;
use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolContext};

pub struct WriteTool;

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
        let file_path = input["file_path"]
            .as_str()
            .context("Failed to get the file path")?;

        let content = input["content"]
            .as_str()
            .context("Failed to get the content.")?;

        fs::write(file_path, content)
            .with_context(|| format!("Failed to write to file:  {{{}}}", file_path))?;

        Ok("Content was written.".into())
    }
}
