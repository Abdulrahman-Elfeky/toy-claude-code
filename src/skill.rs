use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    fs::{read_dir, read_to_string},
    io,
};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Skill {
    pub name: String,
    pub description: String,

    #[serde(flatten)]
    pub extra: HashMap<String, String>,
}

pub fn read_skills() -> Result<Option<Vec<Skill>>> {
    let entries = match read_dir("./.claude/skills") {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).context("Failed to read {{./.claude/skills}} dir"),
    };

    let mut skills = Vec::new();

    for entry in entries {
        let entry = entry?;
        anyhow::ensure!(
            entry.file_type()?.is_dir(),
            "./.claude/skills should contain directories"
        );

        let mut path = entry.path();
        path.push("SKILL.md");

        let content =
            read_to_string(&path).with_context(|| format!("Failed to read: {:?}", path))?;
        let parts: Vec<_> = content.splitn(3, "---").collect();

        let skill = yaml_serde::from_str::<Skill>(parts[1]).context("Failed to parse skill")?;
        skills.push(skill);
    }

    Ok(Some(skills))
}

pub fn read_skill_body(name: &str, args: &[&str]) -> Result<String> {
    dbg!(name, args);
    let content = read_to_string(format!("./.claude/skills/{}/SKILL.md", name))
        .with_context(|| format!("failed to read skills/{}/SKILL.md", name))?;
    let parts: Vec<_> = content.splitn(3, "---").collect();

    let mut body = format!(
        "Skill: {} (located at directory: .claude/skills/{}/)\n\
        Paths in the instructions below are relative to that folder.\n\n{}\n\n\
        just execute this instructions and don't try to call \"Skill\" tool for it",
        name, name, parts[2]
    );

    for (idx, arg_val) in args.iter().enumerate() {
        body = body.replace(&format! {"${idx}"}, arg_val);
        body = body.replace(&format!("$ARGUMENTS[{idx}]"), arg_val);
    }

    body = body.replace("$ARGUMENTS", &args.join(" "));
    Ok(body)
}
