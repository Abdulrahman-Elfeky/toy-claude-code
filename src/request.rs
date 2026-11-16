use std::fs;

use anyhow::Context;
use serde_json::Value;

use crate::{skill::read_skill_body, tool::Tool};

#[derive(serde::Serialize)]
pub struct Request {
    messages: Vec<Message>,
    model: &'static str,
    tools: Vec<serde_json::Value>,
}

impl Request {
    pub fn new() -> Self {
        Request {
            messages: vec![],
            model: "anthropic/claude-haiku-4.5",
            tools: vec![Tool::read(), Tool::write(), Tool::bash(), Tool::skill()],
        }
    }

    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
    }
}

impl From<Message> for Request {
    fn from(message: Message) -> Self {
        Request {
            messages: vec![message],
            model: "anthropic/claude-haiku-4.5",
            tools: vec![Tool::read(), Tool::write(), Tool::bash(), Tool::skill()],
        }
    }
}

impl From<Vec<Message>> for Request {
    fn from(messages: Vec<Message>) -> Self {
        Request {
            messages,
            model: "anthropic/claude-haiku-4.5",
            tools: vec![Tool::read(), Tool::write(), Tool::bash(), Tool::skill()],
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "role")]
pub enum Message {
    #[serde(rename = "system")]
    SystemMessage { content: String },

    #[serde(rename = "user")]
    UserMessage { content: String },

    #[serde(rename = "tool")]
    ToolResponseMessage {
        content: String,
        tool_call_id: String,
    },

    #[serde(rename = "assistant")]
    AssistantMessage {
        content: Option<String>,
        tool_calls: Option<Vec<ToolCall>>,
    },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCall {
    id: String,
    #[serde(rename = "type")]
    type_: String,
    function: Function,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Function {
    name: String,
    arguments: String,
}

impl ToolCall {
    pub fn exec(self) -> anyhow::Result<Message> {
        // execute the tool and push the output into messages
        match self.function.name.as_str() {
            "Read" => {
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .context("Failed to parse the tool arguments")?;

                let file_path = args["file_path"]
                    .as_str()
                    .context("Failed to get the file path")?;

                let content = fs::read_to_string(file_path)
                    .with_context(|| format!("Failed to read the file: {{{}}}", file_path))?;

                Ok(Message::ToolResponseMessage {
                    content,
                    tool_call_id: self.id,
                })
            }
            "Write" => {
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .context("Failed to parse the tool arguments")?;

                let file_path = args["file_path"]
                    .as_str()
                    .context("Failed to get the file path")?;

                let content = args["content"]
                    .as_str()
                    .context("Failed to get the content.")?;

                fs::write(file_path, content)
                    .with_context(|| format!("Failed to write to file:  {{{}}}", file_path))?;

                Ok(Message::ToolResponseMessage {
                    content: "content was written.".into(),
                    tool_call_id: self.id,
                })
            }
            "Bash" => {
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .context("Failed to parse the tool arguments")?;

                let full_command = args["command"]
                    .as_str()
                    .context("Bash tool is missing command")?;

                let output = std::process::Command::new("sh")
                    .args(["-c", full_command])
                    .output()
                    .with_context(|| format!("Failed to execute the cmd: {{{}}}", full_command))?;

                Ok(Message::ToolResponseMessage {
                    content: format!(
                        "stdout: {}, stderr: {}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr),
                    ),
                    tool_call_id: self.id,
                })
            }
            "Skill" => {
                dbg!("skill tool call");
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .context("Failed to parse the tool arguments")?;

                let name = args["name"]
                    .as_str()
                    .context("Skill tool is missing name")?;

                let skill_args = args["args"]
                    .as_str()
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>();

                Ok(Message::UserMessage {
                    content: read_skill_body(name, &skill_args)
                        .context("Failed to read skill body")?,
                })
            }
            _ => {
                unreachable!("Unknown tool call")
            }
        }
    }
}
