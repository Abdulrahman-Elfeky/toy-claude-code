use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Map, Value, json};
use std::{collections::HashMap, env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[derive(serde::Serialize)]
struct Tool {
    #[serde(rename = "type")]
    type_: String,
    function: Function,
}

impl Tool {
    fn read() -> Self {
        Tool {
            type_: "function".into(),
            function: Function {
                name: "read".to_string(),
                description: Some("Read and return the contents of a file".into()),
                parameters: Parameters {
                    type_: "object".into(),
                    properties: [(
                        "file_path".to_string(),
                        FunctionArg {
                            type_: "string".into(),
                            description: "The path to the file to read".into(),
                        },
                    )]
                    .into(),
                    required: vec!["file_path".into()],
                },
            },
        }
    }
}

#[derive(serde::Serialize)]
struct Function {
    name: String,
    description: Option<String>,
    parameters: Parameters,
}

#[derive(serde::Serialize)]
struct Parameters {
    type_: String,
    properties: HashMap<String, FunctionArg>,
    required: Vec<String>,
}

#[derive(serde::Serialize)]
struct FunctionArg {
    #[serde(rename = "type")]
    type_: String,
    description: String,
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

    if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        println!("{}", content);
    }

    Ok(())
}
