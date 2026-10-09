use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    fs::{read_dir, read_to_string},
};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Skill {
    pub name: String,
    pub description: String,

    #[serde(flatten)]
    pub extra: HashMap<String, String>,
}

pub fn read_skills() -> Result<Vec<Skill>> {
    let mut skills = Vec::new();

    for entry in read_dir("./.claude/skills").context("Failed to read {{./.claude/skills}} dir")? {
        let entry = entry?;
        anyhow::ensure!(
            entry.file_type()?.is_dir(),
            "./.claude/skills should contain directories"
        );

        let mut path = entry.path();
        path.push("SKILL.md");

        let content = read_to_string(&path).context(format!("Failed to read: {:?}", path))?;
        let parts: Vec<_> = content.splitn(3, "---").collect();

        let skill = yaml_serde::from_str::<Skill>(parts[1]).context("Failed to parse skill")?;
        skills.push(skill);
    }

    Ok(skills)
}
