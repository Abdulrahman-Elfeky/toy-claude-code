use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    fs::{read_dir, read_to_string},
    io,
    path::Path,
};

use serde::Deserialize;

pub struct Skill {
    pub frontmatter: Frontmatter,
    pub body: String,
}

impl Skill {
    pub fn body(&self, args: &[&str]) -> String {
        let mut body = format!(
            "Skill: {} (located at directory: .claude/skills/{}/)\n\
            Paths in the instructions below are relative to that folder.\n\
            Here's (./claude/skills/{}/SKILL.md) contents:\n\n{}\n\n\
            just execute this instructions and don't try to call \"Skill\" tool for it",
            self.frontmatter.name, self.frontmatter.name, self.frontmatter.name, self.body
        );

        for (idx, arg_val) in args.iter().enumerate() {
            body = body.replace(&format! {"${idx}"}, arg_val);
            body = body.replace(&format!("$ARGUMENTS[{idx}]"), arg_val);
        }

        body.replace("$ARGUMENTS", &args.join(" "))
    }

    pub fn context(&self) -> Option<&String> {
        self.frontmatter.extra.get("context")
    }
}

#[derive(Debug, Deserialize)]
pub struct Frontmatter {
    pub name: String,
    pub description: String,
    #[serde(flatten)]
    pub extra: HashMap<String, String>,
}

pub fn read_skills<P: AsRef<Path>>(path: P) -> Result<HashMap<String, Skill>> {
    let entries = match read_dir(path) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(e) => return Err(e).context("Failed to read {{./.claude/skills}} dir"),
    };

    let mut skills = HashMap::new();

    for entry in entries {
        let entry = entry?;
        anyhow::ensure!(
            entry.file_type()?.is_dir(),
            "./.claude/skills should contain directories"
        );

        let mut path = entry.path();
        path.push("SKILL.md");

        let file = read_to_string(&path).with_context(|| format!("Failed to read: {:?}", path))?;
        let (frontmatter, body) = markdown_frontmatter::parse(&file)?;
        let body = body.to_string();

        let skill = Skill { frontmatter, body };
        skills.insert(skill.frontmatter.name.clone(), skill);
    }

    Ok(skills)
}
