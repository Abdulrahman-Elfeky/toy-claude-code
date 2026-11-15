use anyhow::Context;
use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::Value;
use std::{env, path::Path, process};

use codecrafters_claude_code::{
    request::{Message, Request},
    skill::{read_skill_body, read_skills},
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

    let client = Client::with_config(config);

    let chat = client.chat();

    let mut request = Request::new();

    if let Some(skills) = read_skills().context("Failed to analyse skills in ./claude/skills")? {
        let mut skills_description = String::from("You have access to the following skills:\n\n");

        for skill in skills {
            skills_description.push_str(&format!("- {}: {}", skill.name, skill.description));
        }

        request.add_message(Message::SystemMessage {
            content: skills_description,
        });
    }

    if args.prompt.starts_with('/') {
        let mut skills = Vec::new();
        let skills_args = args
            .prompt
            .split_whitespace()
            .skip_while(|&token| {
                if token.starts_with('/')
                    && Path::new(&format!("./.claude/skills/{}/SKILL.md", &token[1..])).exists()
                {
                    skills.push(token);
                    true
                } else {
                    false
                }
            })
            .collect::<Vec<_>>();

        for name in skills {
            let mut content = format!(
                "Skill: {} (located at directory: .claude/skills/{}/)\n\
                Paths in the instructions below are relative to that folder.\n\n",
                name, name
            );
            content.push_str(&read_skill_body(name).context("Failed to read skill body")?);

            for (idx, arg_val) in skills_args.iter().enumerate() {
                content = content.replace(&format! {"${idx}"}, arg_val);
                content = content.replace(&format!("$ARGUMENTS[{idx}]"), arg_val);
            }

            content = content.replace("$ARGUMENTS", &skills_args.join(" "));

            request.add_message(Message::UserMessage { content });
        }
    } else {
        request.add_message(Message::UserMessage {
            content: args.prompt,
        });
    }

    loop {
        let mut response: Value = chat
            .create_byot(&request)
            .await
            .context("Failed to create response")?;

        let message: Message = serde_json::from_value(response["choices"][0]["message"].take())
            .context("Failed to parse the response message")?;

        request.add_message(message.clone());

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

                for c in tool_calls.into_iter().flatten() {
                    let message = c.exec().context("Failed to execute tool")?;
                    request.add_message(message);
                }
            }
            _ => unreachable!(),
        }
    }

    Ok(())
}
