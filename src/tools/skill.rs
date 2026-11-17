use std::collections::HashMap;

use anyhow::Context;
use async_trait::async_trait;
use serde_json::json;

use crate::{
    agent::run_agent,
    skills::Skill,
    tools::{Tool, ToolContext},
    types::Message,
};

pub struct SkillTool {
    pub skills: HashMap<String, Skill>,
}

#[async_trait]
impl Tool for SkillTool {
    fn name(&self) -> &str {
        "Skill"
    }

    fn schema(&self) -> serde_json::Value {
        json!(
            {
                "type": "function",
                "function": {
                "name": "Skill",
                "description": "Load a skill's instructions into the conversation",
                "parameters": {
                    "type": "object",
                    "required": ["name"],
                    "properties": {
                    "name": { "type": "string", "description": "The name of the skill to use" },
                    "args": { "type": "string", "description": "Optional arguments for the skill" }
                    }
                }
                }
            }
        )
    }

    async fn execute(&self, input: serde_json::Value, ctx: &ToolContext) -> anyhow::Result<String> {
        let name = input["name"]
            .as_str()
            .context("Skill tool is missing name")?;

        let skill_args = input["args"]
            .as_str()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>();

        let skill = self
            .skills
            .get(name)
            .with_context(|| format!("Cannot find {{{}}} skill", name))?;
        if skill.context().is_some_and(|c| c == "fork") {
            return run_agent(
                vec![Message::UserMessage {
                    content: skill.body(&skill_args),
                }],
                ctx.client.clone(),
                ctx.registry.clone(),
            )
            .await;
        }

        Ok(skill.body(&skill_args))
    }
}
