use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, fs, process};

mod tool;

use tool::Tool;

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    dbg!(&json!({
        "messages": [
            {
                "role": "user",
                "content": args.prompt
            }
        ],
        "model": "anthropic/claude-haiku-4.5",
        "tools":[Tool::read()],
    }));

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

    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt
                }
            ],
            "model": "anthropic/claude-haiku-4.5",
            "tools":[Tool::read()],
        }))
        .await?;

    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let tool_calls = &response["choices"][0]["message"]["tool_calls"];
    // dbg!(&tool_calls);
    if !tool_calls.is_null() {
        match tool_calls[0]["function"]["name"].as_str() {
            Some("read") => {
                let args: Value =
                    serde_json::from_str(tool_calls[0]["function"]["arguments"].as_str().unwrap())
                        .unwrap();
                let file_path = args["parameter"].as_str().unwrap();
                println!("{}", fs::read_to_string(file_path).unwrap());
            }
            _ => {
                unreachable!()
            }
        }
    } else if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        println!("{}", content);
    }

    // if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
    //     println!("{}", content);
    // }

    Ok(())
}
