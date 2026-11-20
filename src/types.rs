#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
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
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub function: Function,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Function {
    pub name: String,
    pub arguments: String,
}
