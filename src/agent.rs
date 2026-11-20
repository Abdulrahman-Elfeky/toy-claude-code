use std::{any::Any, sync::Arc};

use anyhow::Context;
use async_openai::{Client, config::OpenAIConfig};
use serde_json::Value;

use crate::{
    tools::{ToolContext, ToolRegistry, lsp::LspTool},
    types::Message,
};

pub async fn run_agent(
    mut messages: Vec<Message>,
    client: Arc<Client<OpenAIConfig>>,
    registry: Arc<ToolRegistry>,
) -> anyhow::Result<String> {
    let chat = client.chat();
    let schemas = registry.schemas();

    let ctx = ToolContext {
        client: client.clone(),
        registry: registry.clone(),
    };

    loop {
        let mut response: Value = chat
            .create_byot(serde_json::json!({
                "messages" : messages,
                "model": "anthropic/claude-haiku-4.5",
                "tools": schemas,
            }))
            .await
            .context("Failed to create response")?;

        let message: Message = serde_json::from_value(response["choices"][0]["message"].take())
            .context("Failed to parse the response message")?;

        messages.push(message.clone());

        if let Message::AssistantMessage {
            content,
            tool_calls,
        } = message
        {
            if response["choices"][0]["finish_reason"] == "stop" {
                return Ok(content.unwrap_or_default());
            }

            for tool_call in tool_calls.into_iter().flatten() {
                let mut content = registry
                    .execute(
                        &tool_call.function.name,
                        serde_json::from_str(&tool_call.function.arguments)?,
                        &ctx,
                    )
                    .await?;

                if let Some(lsp_tool) = registry.tools.get("LSP").cloned() {
                    let lsp_tool = lsp_tool as Arc<dyn Any + Send + Sync>;
                    let lsp_tool = lsp_tool
                        .downcast::<LspTool>()
                        .expect("LspTool was expected");
                    content.push_str(
                        //dbg!(
                        &format! {"\n\n{}",lsp_tool.client.lock().unwrap().get_diagnostics()?},
                        //)
                    );
                }

                messages.push(Message::ToolResponseMessage {
                    tool_call_id: tool_call.id,
                    content,
                });
            }
        }
    }
}
