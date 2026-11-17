use std::fs;

use anyhow::Context;
use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolContext};

pub struct ReadTool;

#[async_trait]
impl Tool for ReadTool {
    fn name(&self) -> &str {
        "Read"
    }

    fn schema(&self) -> serde_json::Value {
        json!(
            {
            "type": "function",
            "function": {
                "name": "Read",
                "description": "Read and return the contents of a file",
                "parameters": {
                "type": "object",
                "properties": {
                    "file_path": {
                    "type": "string",
                    "description": "The path to the file to read"
                    }
                },
                "required": ["file_path"]
                }
            }
            }
        )
    }

    async fn execute(&self, input: serde_json::Value, _: &ToolContext) -> anyhow::Result<String> {
        let file_path = input["file_path"]
            .as_str()
            .context("Failed to get the file path")?;

        fs::read_to_string(file_path)
            .with_context(|| format!("Failed to read the file: {{{}}}", file_path))
    }
}
