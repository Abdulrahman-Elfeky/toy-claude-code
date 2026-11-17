use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolContext};

pub struct LspTool;

#[async_trait]
impl Tool for LspTool {
    fn name(&self) -> &str {
        "LSP"
    }

    fn schema(&self) -> serde_json::Value {
        json!(
            {
                "type": "function",
                "function": {
                    "name": "LSP",
                    "description": "Returns the file, line, and character where a symbol is defined.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                        "operation": {
                            "type": "string",
                            "enum": ["goToDefinition"]
                        },
                        "filePath": {
                            "type": "string",
                            "description": "Absolute path, or a path relative to the agent's current working directory."
                        },
                        "line": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "1-based line number of the symbol."
                        },
                        "character": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "1-based character offset in UTF-16 code units (same as character count for ASCII)."
                        }
                        },
                        "required": ["operation", "filePath", "line", "character"]
                    }
                }
            }
        )
    }

    async fn execute(
        &self,
        _input: serde_json::Value,
        _ctx: &ToolContext,
    ) -> anyhow::Result<String> {
        Ok("LSP is not implemented yet".into())
    }
}
