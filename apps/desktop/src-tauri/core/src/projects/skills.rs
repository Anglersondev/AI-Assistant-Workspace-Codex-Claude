//! Ready-made requests as skills of both agents (D-18):
//! `.agents/skills/<name>/SKILL.md` for Codex and
//! `.claude/skills/<name>/SKILL.md` for Claude Code, written from one text.
//!
//! Both run only when the person asks (`$name` in Codex, `/name` in Claude
//! Code): Claude Code reads `disable-model-invocation: true`, and Codex reads
//! `policy.allow_implicit_invocation: false` from `agents/openai.yaml`
//! (sources in docs/decisoes.md, D-24).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::error::{CoreError, Result};

use super::{names, safe};

pub const CODEX_DIR: &str = ".agents/skills";
pub const CLAUDE_DIR: &str = ".claude/skills";
const MAX_DESCRIPTION: usize = 500;
const MAX_BODY: usize = 60 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillDraft {
    pub name: String,
    pub description: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SkillInfo {
    pub name: String,
    pub description: Option<String>,
    pub codex: bool,
    pub claude: bool,
}

fn folder(agent: Agent) -> &'static str {
    match agent {
        Agent::Codex => CODEX_DIR,
        Agent::Claude => CLAUDE_DIR,
    }
}

pub fn skill_file(agent: Agent, name: &str) -> String {
    format!("{}/{name}/SKILL.md", folder(agent))
}

/// One line, in double quotes, so any text is valid YAML.
fn yaml_text(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("\"{}\"", line.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Claude Code replaces `$ARGUMENTS`, `$0`, `$1`… inside a skill; a literal
/// one is written `\$` (code.claude.com/docs/en/skills).
fn escape_for_claude(body: &str) -> String {
    let bytes = body.as_bytes();
    let mut out = String::with_capacity(body.len());
    for (i, c) in body.char_indices() {
        if c == '$' && (i == 0 || bytes[i - 1] != b'\\') {
            let rest = &body[i + 1..];
            if rest.starts_with(|n: char| n.is_ascii_digit()) || rest.starts_with("ARGUMENTS") {
                out.push('\\');
            }
        }
        out.push(c);
    }
    out
}

pub fn codex_text(draft: &SkillDraft) -> String {
    format!(
        "---\nname: {}\ndescription: {}\n---\n\n{}\n",
        draft.name,
        yaml_text(&draft.description),
        draft.body.trim_end()
    )
}

pub const CODEX_POLICY: &str = "policy:\n  allow_implicit_invocation: false\n";

pub fn claude_text(draft: &SkillDraft) -> String {
    format!(
        "---\nname: {}\ndescription: {}\ndisable-model-invocation: true\n---\n\n{}\n",
        draft.name,
        yaml_text(&draft.description),
        escape_for_claude(draft.body.trim_end())
    )
}

pub fn validate(draft: &SkillDraft) -> Result<()> {
    if !names::valid_skill_name(&draft.name) {
        return Err(CoreError::rule("skill.invalid_name", draft.name.clone()));
    }
    let description = draft.description.trim();
    if description.is_empty() || description.chars().count() > MAX_DESCRIPTION {
        return Err(CoreError::rule(
            "skill.invalid_description",
            draft.name.clone(),
        ));
    }
    if draft.body.trim().is_empty() || draft.body.len() > MAX_BODY {
        return Err(CoreError::rule("skill.invalid_body", draft.name.clone()));
    }
    Ok(())
}

/// Whether anything exists at the skill's folder for `agent`.
pub fn exists(project: &Path, agent: Agent, name: &str) -> bool {
    safe::join(project, &format!("{}/{name}", folder(agent)))
        .map(|p| fs::symlink_metadata(p).is_ok())
        .unwrap_or(true)
}

/// Files of one agent's copy, relative to the project.
pub fn files_for(agent: Agent, draft: &SkillDraft) -> Vec<(String, String)> {
    match agent {
        Agent::Codex => vec![
            (skill_file(Agent::Codex, &draft.name), codex_text(draft)),
            (
                format!("{CODEX_DIR}/{}/agents/openai.yaml", draft.name),
                CODEX_POLICY.to_string(),
            ),
        ],
        Agent::Claude => vec![(skill_file(Agent::Claude, &draft.name), claude_text(draft))],
    }
}

/// Adds the skill for both agents. Refuses when either copy already exists,
/// so nothing is half-written or replaced.
pub fn add(project: &Path, draft: &SkillDraft) -> Result<Vec<String>> {
    validate(draft)?;
    for agent in [Agent::Codex, Agent::Claude] {
        if exists(project, agent, &draft.name) {
            return Err(CoreError::rule("skill.exists", draft.name.clone()));
        }
    }
    let mut written = Vec::new();
    for agent in [Agent::Codex, Agent::Claude] {
        for (path, text) in files_for(agent, draft) {
            safe::write_new(project, &path, text.as_bytes())?;
            written.push(path);
        }
    }
    Ok(written)
}

/// Skills found in either folder, by name.
pub fn list(project: &Path) -> Vec<SkillInfo> {
    let mut found: Vec<SkillInfo> = Vec::new();
    for agent in [Agent::Codex, Agent::Claude] {
        let Ok(dir) = safe::join(project, folder(agent)) else {
            continue;
        };
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let file = skill_file(agent, &name);
            if !safe::is_file(project, &file) {
                continue;
            }
            let description = safe::read_limited(project, &file, 256 * 1024)
                .ok()
                .flatten()
                .and_then(|bytes| {
                    frontmatter_value(&String::from_utf8_lossy(&bytes), "description")
                });
            let info = match found.iter_mut().find(|s| s.name == name) {
                Some(info) => info,
                None => {
                    found.push(SkillInfo {
                        name: name.clone(),
                        description: None,
                        codex: false,
                        claude: false,
                    });
                    found.last_mut().expect("just pushed")
                }
            };
            match agent {
                Agent::Codex => info.codex = true,
                Agent::Claude => info.claude = true,
            }
            if info.description.is_none() {
                info.description = description;
            }
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// A top-level value of the YAML front matter, without quotes.
pub fn frontmatter_value(text: &str, key: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        if let Some(value) = line.strip_prefix(key).and_then(|r| r.strip_prefix(':')) {
            let value = value.trim();
            let unquoted = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .map(|v| v.replace("\\\"", "\"").replace("\\\\", "\\"))
                .or_else(|| {
                    value
                        .strip_prefix('\'')
                        .and_then(|v| v.strip_suffix('\''))
                        .map(|v| v.replace("''", "'"))
                })
                .unwrap_or_else(|| value.to_string());
            return Some(unquoted).filter(|v| !v.is_empty());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(body: &str) -> SkillDraft {
        SkillDraft {
            name: "revisar".into(),
            description: "Revisa \"tudo\"\ncom calma".into(),
            body: body.into(),
        }
    }

    #[test]
    fn text_has_the_documented_front_matter() {
        let d = draft("Faça a revisão.\n");
        assert_eq!(
            codex_text(&d),
            "---\nname: revisar\ndescription: \"Revisa \\\"tudo\\\" com calma\"\n---\n\nFaça a revisão.\n"
        );
        assert!(claude_text(&d).contains("\ndisable-model-invocation: true\n---\n"));
        assert_eq!(
            frontmatter_value(&codex_text(&d), "description").as_deref(),
            Some("Revisa \"tudo\" com calma")
        );
    }

    #[test]
    fn claude_placeholders_are_escaped_only_for_claude() {
        let d = draft("Custa $1.00, use $ARGUMENTS e \\$2; $HOME fica.");
        assert!(claude_text(&d).contains("Custa \\$1.00, use \\$ARGUMENTS e \\$2; $HOME fica."));
        assert!(codex_text(&d).contains("Custa $1.00, use $ARGUMENTS"));
    }
}
