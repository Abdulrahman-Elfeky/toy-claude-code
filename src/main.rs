use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::Value;
use std::{env, process};

mod request;
mod tool;

use crate::request::{Message, Request};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    let chat = client.chat();

    let mut messages = vec![Message::UserMessage {
        content: args.prompt,
    }];

    loop {
        let mut response: Value = chat.create_byot(Request::new(&messages)).await?;

        let message: Message = serde_json::from_value(response["choices"][0]["message"].take())
            .expect("Failed to parse the response message");

        messages.push(message.clone());

        match message {
            Message::AssistantMessage {
                content,
                tool_calls,
            } => {
                if response["choices"][0]["finish_reason"] == "stop" {
                    {
                        println!("{}", content.unwrap_or_default());
                    }
                    break;
                }

                tool_calls
                    .into_iter()
                    .flatten()
                    .for_each(|c| c.exec(&mut messages));
            }
            _ => unreachable!(),
        }
    }

    Ok(())
}
