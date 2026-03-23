use std::fs;

use serde_json::Value;

use crate::tool::Tool;

#[derive(serde::Serialize)]
pub struct Request<'a> {
    messages: &'a Vec<Message>,
    model: &'static str,
    tools: Vec<serde_json::Value>,
}

impl<'a> Request<'a> {
    pub fn new(messages: &'a Vec<Message>) -> Self {
        Request {
            messages,
            model: "anthropic/claude-haiku-4.5",
            tools: vec![Tool::read(), Tool::write(), Tool::bash()],
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "role")]
pub enum Message {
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

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCall {
    id: String,
    #[serde(rename = "type")]
    type_: String,
    function: Function,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Function {
    name: String,
    arguments: String,
}

impl ToolCall {
    pub fn exec(self, messages: &mut Vec<Message>) {
        // execute the tool and push the output into messages
        match self.function.name.as_str() {
            "Read" => {
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .expect("Failed to parse the tool arguments");

                let file_path = args["file_path"]
                    .as_str()
                    .expect("Failed to get the file path");
                let content = fs::read_to_string(file_path).expect("Failed to read the file");

                messages.push(Message::ToolResponseMessage {
                    content,
                    tool_call_id: self.id,
                });
            }
            "Write" => {
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .expect("Failed to parse the tool arguments");

                let file_path = args["file_path"]
                    .as_str()
                    .expect("Failed to get the file path");

                let content = args["content"]
                    .as_str()
                    .expect("Failed to get the content.");

                fs::write(file_path, content).expect("Failed to write to file.");

                messages.push(Message::ToolResponseMessage {
                    content: "content was written.".into(),
                    tool_call_id: self.id,
                });
            }
            "Bash" => {
                let args: Value = serde_json::from_str(&self.function.arguments.as_str())
                    .expect("Failed to parse the tool arguments");
                let mut full_command = args["command"].as_str().unwrap().split_whitespace();

                let cmd = std::process::Command::new(full_command.next().unwrap())
                    .args(full_command)
                    .output()
                    .expect("Failed to execute the cmd.");

                messages.push(Message::ToolResponseMessage {
                    content: format!(
                        "stdout: {}, stderr: {}",
                        String::from_utf8_lossy(&cmd.stdout),
                        String::from_utf8_lossy(&cmd.stderr),
                    ),
                    tool_call_id: self.id,
                });
            }
            _ => {
                unreachable!()
            }
        }
    }
}
