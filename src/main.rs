use anyhow::Context;
use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use std::{
    env, process,
    sync::{Arc, Mutex},
};

use codecrafters_claude_code::{
    agent::run_agent,
    lsp_client::LspClient,
    skills::read_skills,
    tools::{
        ToolRegistry, bash::BashTool, lsp::LspTool, read::ReadTool, skill::SkillTool,
        write::WriteTool,
    },
    types::Message,
};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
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

    let mut messages = Vec::new();

    let skills =
        read_skills("./.claude/skills").context("Failed to analyse skills in ./.claude/skills")?;

    if !skills.is_empty() {
        let mut skills_description = String::from("You have access to the following skills:\n\n");

        for (name, skill) in &skills {
            skills_description
                .push_str(&format!("- {}: {}\n", name, skill.frontmatter.description));
        }

        skills_description.push_str(
            "\nIf a skill matches the user's request, call the Skill tool with its name and follow the instructions it returns.",
        );

        messages.push(Message::SystemMessage {
            content: skills_description,
        });
    }

    if args.prompt.starts_with('/') {
        let mut invoked_skills = Vec::new();
        let skills_args = args
            .prompt
            .split_whitespace()
            .skip_while(|&token| {
                if token.starts_with('/') && skills.contains_key(&token[1..]) {
                    invoked_skills.push(&token[1..]);
                    if skills
                        .get(&token[1..])
                        .unwrap()
                        .context()
                        .is_some_and(|s| s == "fork")
                    {
                        return false;
                    }
                    true
                } else {
                    false
                }
            })
            .collect::<Vec<_>>();

        for name in invoked_skills {
            let content = skills.get(name).unwrap().body(&skills_args);
            messages.push(Message::UserMessage { content });
        }
    } else {
        messages.push(Message::UserMessage {
            content: args.prompt,
        });
    }

    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(ReadTool));
    registry.register(Arc::new(BashTool));
    registry.register(Arc::new(SkillTool { skills }));

    let lsp_client = LspClient::from_environment().context("Cannot connect to language server")?;
    if let Some(client) = lsp_client {
        let client = Arc::new(Mutex::new(client));
        registry.register(Arc::new(LspTool {
            client: client.clone(),
        }));

        registry.register(Arc::new(WriteTool::with_lsp(client)));
    } else {
        registry.register(Arc::new(WriteTool::new()));
    }

    let client = Arc::new(Client::with_config(config));
    let registry = Arc::new(registry);

    let answer = run_agent(messages, client, registry).await?;

    println!("{}", answer);

    Ok(())
}
