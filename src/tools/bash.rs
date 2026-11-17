use anyhow::Context;
use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolContext};

pub struct BashTool;

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> &str {
        "Bash"
    }

    fn schema(&self) -> serde_json::Value {
        json!(
            {
            "type": "function",
            "function": {
                "name": "Bash",
                "description": "Execute a shell command",
                "parameters": {
                "type": "object",
                "required": ["command"],
                "properties": {
                    "command": {
                    "type": "string",
                    "description": "The command to execute"
                    }
                }
                }
            }
            }
        )
    }

    async fn execute(&self, input: serde_json::Value, _: &ToolContext) -> anyhow::Result<String> {
        let full_command = input["command"]
            .as_str()
            .context("Bash tool is missing command")?;

        let output = std::process::Command::new("sh")
            .args(["-c", full_command])
            .output()
            .with_context(|| format!("Failed to execute the cmd: {{{}}}", full_command))?;

        Ok(format!(
            "stdout: {}, stderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        ))
    }
}
