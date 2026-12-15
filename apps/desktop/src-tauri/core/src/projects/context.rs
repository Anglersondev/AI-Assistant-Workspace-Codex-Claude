//! Context audit: what each agent loads at the start of every session, how
//! big it is, and the problems version 1 looked for (credentials, missing
//! imports and references, repeated text, too many checkpoints), plus the
//! limits of D-18 (200 lines per file for Claude Code, 32 KiB for Codex).
//!
//! Sizes in tokens are estimates (bytes ÷ 4), never measurements, and the
//! interface says so. A suspected credential is reported by file and line
//! only; its value is never returned.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::agents::Agent;
use crate::error::Result;
use crate::secrets;

use super::skills::{self, SkillInfo};
use super::{Lang, layout, progress, safe};

/// Codex's default `project_doc_max_bytes` (read in the 0.177.4 binary).
pub const CODEX_LIMIT: u64 = 32 * 1024;
/// "Near the limit": 90 %.
pub const CODEX_NEAR: u64 = CODEX_LIMIT * 9 / 10;
/// Anthropic's target per CLAUDE.md file (code.claude.com/docs/en/memory).
pub const CLAUDE_LINES: usize = 200;
/// Claude Code follows imports up to four hops.
pub const IMPORT_DEPTH: usize = 4;
pub const FILE_WARN: u64 = 12_000;
pub const PROGRESS_WARN: u64 = 8_000;
const SCAN_MAX: u64 = 1024 * 1024;
const SECRETS_PER_FILE: usize = 5;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ContextFile {
    pub path: String,
    pub bytes: u64,
    pub lines: usize,
    /// Agents that load this file at the start of every session.
    pub loaded_by: Vec<Agent>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Finding {
    pub id: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u64>,
}

impl Finding {
    fn new(id: &'static str) -> Self {
        Finding {
            id,
            path: None,
            detail: None,
            value: None,
        }
    }
    fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
    fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    fn value(mut self, value: u64) -> Self {
        self.value = Some(value);
        self
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Audit {
    pub language: Lang,
    pub files: Vec<ContextFile>,
    /// Bytes Codex loads from the project at start.
    pub codex_bytes: u64,
    /// Bytes Claude Code loads from the project at start (with imports).
    pub claude_bytes: u64,
    pub findings: Vec<Finding>,
    pub skills: Vec<SkillInfo>,
    pub progress_file: String,
    pub checkpoints: usize,
}

fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

fn text_of(path: &Path) -> String {
    match fs::metadata(path) {
        Ok(meta) if meta.len() <= SCAN_MAX => fs::read(path)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn size_of(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// `@path` imports of a Claude Code file, skipping code blocks and code spans
/// (the parser of version 1, matching the documented behaviour).
pub fn imports_of(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fence = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut plain = String::new();
        let mut in_code = false;
        for c in line.chars() {
            if c == '`' {
                in_code = !in_code;
                plain.push(' ');
            } else if !in_code {
                plain.push(c);
            }
        }
        for (i, word) in plain.split_whitespace().enumerate() {
            let _ = i;
            let Some(token) = word.strip_prefix('@') else {
                continue;
            };
            let token = token.trim_end_matches(['.', ',', ';', ':', ')']);
            if token.contains('/') || token.contains('.') {
                found.push(token.to_string());
            }
        }
    }
    found
}

fn resolve(base: &Path, token: &str) -> PathBuf {
    if let Some(rest) = token.strip_prefix("~/")
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }
    let path = Path::new(token);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    }
}

/// Lines of 25 characters or more that are not headings.
fn meaningful(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.chars().count() >= 25 && !l.starts_with('#') && !l.starts_with("<!--"))
        .map(str::to_string)
        .collect()
}

/// `*.md` paths mentioned in a file (version 1's reference check).
fn references(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for raw in text.split(|c: char| c.is_whitespace() || "(`\"'[]<>,;".contains(c)) {
        let word = raw.trim_end_matches(['.', ':', ')']);
        let word = word.strip_prefix("./").unwrap_or(word);
        if word.len() > 3
            && word.ends_with(".md")
            && word
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
            && word
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_./-".contains(c))
            && !word.contains("..")
        {
            found.insert(word.to_string());
        }
    }
    found
}

fn scan_secrets(findings: &mut Vec<Finding>, label: &str, text: &str) {
    let mut reported = 0;
    for (number, line) in text.lines().enumerate() {
        if secrets::contains(line) {
            findings.push(Finding::new("secret").path(label).value(number as u64 + 1));
            reported += 1;
            if reported == SECRETS_PER_FILE {
                break;
            }
        }
    }
}

pub fn audit(project: &Path, fallback: Lang) -> Result<Audit> {
    let lang = layout::detect(project, fallback);
    let layout = lang.layout();
    let mut findings = Vec::new();
    let mut files: Vec<ContextFile> = Vec::new();
    let add_file =
        |files: &mut Vec<ContextFile>, path: &str, text: &str, bytes: u64, agent: Option<Agent>| {
            if let Some(existing) = files.iter_mut().find(|f| f.path == path) {
                if let Some(agent) = agent
                    && !existing.loaded_by.contains(&agent)
                {
                    existing.loaded_by.push(agent);
                }
                return;
            }
            files.push(ContextFile {
                path: path.to_string(),
                bytes,
                lines: text.lines().count(),
                loaded_by: agent.into_iter().collect(),
            });
        };

    // Codex: AGENTS.override.md replaces AGENTS.md.
    let override_path = project.join("AGENTS.override.md");
    let agents_path = project.join("AGENTS.md");
    let has_override = regular(&override_path);
    let has_agents = regular(&agents_path);
    if has_override && has_agents {
        findings.push(Finding::new("override").path("AGENTS.override.md"));
    }
    let codex_entry = if has_override {
        Some("AGENTS.override.md")
    } else if has_agents {
        Some("AGENTS.md")
    } else {
        None
    };
    let mut codex_bytes = 0;
    if let Some(entry) = codex_entry {
        let path = project.join(entry);
        let text = text_of(&path);
        codex_bytes = size_of(&path);
        add_file(&mut files, entry, &text, codex_bytes, Some(Agent::Codex));
        if codex_bytes > CODEX_LIMIT {
            findings.push(Finding::new("codex_limit").path(entry).value(codex_bytes));
        } else if codex_bytes >= CODEX_NEAR {
            findings.push(
                Finding::new("codex_near_limit")
                    .path(entry)
                    .value(codex_bytes),
            );
        }
        for reference in references(&text) {
            if fs::symlink_metadata(project.join(&reference)).is_err() {
                findings.push(Finding::new("missing_ref").path(entry).detail(reference));
            }
        }
    }

    // Claude Code: CLAUDE.md and CLAUDE.local.md with their imports, or
    // AGENTS.md when neither exists.
    let claude_roots: Vec<&str> = ["CLAUDE.md", "CLAUDE.local.md"]
        .into_iter()
        .filter(|n| regular(&project.join(n)))
        .collect();
    let mut claude_bytes = 0;
    let mut claude_set: Vec<(String, String)> = Vec::new();
    let mut visited: BTreeSet<PathBuf> = BTreeSet::new();
    #[allow(clippy::too_many_arguments)]
    fn walk(
        project: &Path,
        path: &Path,
        label: &str,
        depth: usize,
        visited: &mut BTreeSet<PathBuf>,
        set: &mut Vec<(String, String)>,
        findings: &mut Vec<Finding>,
        bytes: &mut u64,
    ) {
        let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if !visited.insert(key) {
            return;
        }
        let text = text_of(path);
        *bytes += size_of(path);
        let base = path.parent().unwrap_or(project).to_path_buf();
        for token in imports_of(&text) {
            let target = resolve(&base, &token);
            if !target.is_file() {
                findings.push(
                    Finding::new("missing_import")
                        .path(label)
                        .detail(format!("@{token}")),
                );
            } else if depth >= IMPORT_DEPTH {
                findings.push(
                    Finding::new("import_depth")
                        .path(label)
                        .detail(format!("@{token}")),
                );
            } else {
                let child = target
                    .strip_prefix(project)
                    .map(|p| safe::relative_text(Path::new(""), p))
                    .unwrap_or_else(|_| token.clone());
                walk(
                    project,
                    &target,
                    &child,
                    depth + 1,
                    visited,
                    set,
                    findings,
                    bytes,
                );
            }
        }
        set.push((label.to_string(), text));
    }
    if claude_roots.is_empty() {
        if has_agents {
            let text = text_of(&agents_path);
            claude_bytes = size_of(&agents_path);
            claude_set.push(("AGENTS.md".into(), text));
        }
    } else {
        for root in &claude_roots {
            walk(
                project,
                &project.join(root),
                root,
                1,
                &mut visited,
                &mut claude_set,
                &mut findings,
                &mut claude_bytes,
            );
        }
        let imports_agents = claude_set.iter().any(|(label, _)| label == "AGENTS.md");
        if has_agents && !imports_agents {
            findings.push(Finding::new("claude_misses_agents").path(claude_roots[0]));
        }
    }
    for (label, text) in &claude_set {
        let bytes = text.len() as u64;
        add_file(&mut files, label, text, bytes, Some(Agent::Claude));
    }
    for (label, text) in &claude_set {
        let lines = text.lines().count();
        if lines > CLAUDE_LINES {
            findings.push(
                Finding::new("long_file")
                    .path(label.clone())
                    .value(lines as u64),
            );
        }
    }
    // Text loaded twice by Claude Code.
    for (i, (first_label, first)) in claude_set.iter().enumerate() {
        let first_lines = meaningful(first);
        for (second_label, second) in claude_set.iter().skip(i + 1) {
            let count = first_lines.intersection(&meaningful(second)).count();
            if count > 0 {
                findings.push(
                    Finding::new("duplicate")
                        .path(format!("{first_label} + {second_label}"))
                        .value(count as u64),
                );
            }
        }
    }
    if codex_entry.is_none() && claude_roots.is_empty() {
        findings.push(Finding::new("no_instructions"));
    }

    // Version 1's structure is still in use.
    if regular(&project.join(layout.v1_instructions)) {
        findings.push(Finding::new("v1_structure").path(layout.v1_instructions));
    }

    // Progress file.
    let progress_path = project.join(layout.progress);
    let mut checkpoints = 0;
    if regular(&progress_path) {
        let text = text_of(&progress_path);
        let bytes = size_of(&progress_path);
        add_file(&mut files, layout.progress, &text, bytes, None);
        if bytes > PROGRESS_WARN {
            findings.push(
                Finding::new("large_progress")
                    .path(layout.progress)
                    .value(bytes),
            );
        }
        checkpoints = progress::checkpoint_count(&text);
        if checkpoints > progress::KEEP + 2 {
            findings.push(Finding::new("checkpoints").value(checkpoints as u64));
        }
    }

    // Large files and credentials in everything listed, plus skills.
    for file in &files {
        if file.bytes > FILE_WARN && file.path != layout.progress {
            findings.push(
                Finding::new("large")
                    .path(file.path.clone())
                    .value(file.bytes),
            );
        }
        let path = project.join(&file.path);
        if size_of(&path) <= SCAN_MAX {
            scan_secrets(&mut findings, &file.path, &text_of(&path));
        }
    }
    let skills = skills::list(project);
    for skill in &skills {
        for agent in [Agent::Codex, Agent::Claude] {
            let relative = skills::skill_file(agent, &skill.name);
            if let Ok(Some(bytes)) = safe::read_limited(project, &relative, SCAN_MAX) {
                scan_secrets(&mut findings, &relative, &String::from_utf8_lossy(&bytes));
            }
        }
        if skill.codex != skill.claude {
            findings.push(
                Finding::new("skill_one_agent")
                    .path(skill.name.clone())
                    .detail(if skill.codex { "codex" } else { "claude" }),
            );
        }
    }

    Ok(Audit {
        language: lang,
        files,
        codex_bytes,
        claude_bytes,
        findings,
        skills,
        progress_file: layout.progress.to_string(),
        checkpoints,
    })
}
