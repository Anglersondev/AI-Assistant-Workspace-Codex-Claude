//! A new project with the structure of D-18, in the chosen language.
//!
//! Essential: `AGENTS.md` (the shared instructions), `CLAUDE.md` (imports
//! `AGENTS.md`), the progress file and the five ready-made requests as skills
//! of both agents. Organized adds the attachments, code and legacy folders, a
//! `README.md` and a `.gitignore`, like version 1's organized layout.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::error::{CoreError, Result};
use crate::process::{self, Invocation};

use super::skills::{self, SkillDraft};
use super::templates::{self, LangTemplates};
use super::{Lang, Layout, names, safe};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Structure {
    Essential,
    Organized,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateRequest {
    /// Folder that will contain the project.
    pub parent: PathBuf,
    pub name: String,
    pub language: Lang,
    pub structure: Structure,
    /// Version 1's grouped layout: `<root>/CODEX/<name>` or `<root>/CLAUDE/<name>`.
    #[serde(default)]
    pub group: Option<Agent>,
    /// Runs `git init` in the new folder (no commit is made).
    #[serde(default)]
    pub git_init: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CreatePlan {
    pub target: PathBuf,
    pub folders: Vec<String>,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Created {
    #[serde(flatten)]
    pub plan: CreatePlan,
    /// `None` when not asked; otherwise whether `git init` succeeded.
    pub git_initialized: Option<bool>,
}

/// The values every template may use.
pub fn template_values<'a>(layout: &'a Layout, name: &'a str) -> [(&'static str, &'a str); 6] {
    [
        ("name", name),
        ("progress", layout.progress),
        ("docs", layout.docs),
        ("attachments", layout.attachments),
        ("code", layout.code),
        ("legacy", layout.legacy),
    ]
}

/// The five ready-made requests of a language, with paths filled in.
pub fn standard_skills(lang: Lang, name: &str) -> Vec<SkillDraft> {
    let t = templates::for_lang(lang);
    let values = template_values(lang.layout(), name);
    t.skills
        .iter()
        .map(|s| SkillDraft {
            name: s.name.clone(),
            description: s.description.clone(),
            body: templates::fill(&s.body, &values),
        })
        .collect()
}

/// Where a grouped project goes: version 1 moved up one level when the
/// chosen folder was itself named CODEX or CLAUDE.
fn group_root(parent: &Path) -> &Path {
    let named = parent
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("codex") || n.eq_ignore_ascii_case("claude"));
    match parent.parent() {
        Some(up) if named => up,
        _ => parent,
    }
}

fn target_of(request: &CreateRequest, name: &str) -> PathBuf {
    match request.group {
        None => request.parent.join(name),
        Some(agent) => {
            let group = match agent {
                Agent::Codex => "CODEX",
                Agent::Claude => "CLAUDE",
            };
            group_root(&request.parent).join(group).join(name)
        }
    }
}

struct Contents {
    folders: Vec<String>,
    files: Vec<(String, String)>,
}

fn contents(request: &CreateRequest, name: &str) -> Contents {
    let layout = request.language.layout();
    let t: &LangTemplates = templates::for_lang(request.language);
    let values = template_values(layout, name);
    let mut files = vec![
        (
            "AGENTS.md".to_string(),
            templates::fill(&t.agents_md, &values),
        ),
        ("CLAUDE.md".to_string(), t.claude_md.clone()),
        (
            layout.progress.to_string(),
            templates::fill(&t.progress_md, &values),
        ),
    ];
    for draft in standard_skills(request.language, name) {
        for agent in [Agent::Codex, Agent::Claude] {
            files.extend(skills::files_for(agent, &draft));
        }
    }
    let mut folders = Vec::new();
    if request.structure == Structure::Organized {
        files.push(("README.md".into(), templates::fill(&t.readme_md, &values)));
        files.push((
            ".gitignore".into(),
            templates::fill(&templates::all().gitignore, &values),
        ));
        folders = vec![
            layout.attachments.to_string(),
            layout.code.to_string(),
            layout.legacy.to_string(),
        ];
    }
    Contents { folders, files }
}

/// What would be created, without touching the disk.
pub fn plan(request: &CreateRequest) -> Result<CreatePlan> {
    let name = names::validate_project_name(&request.name)?;
    if !request.parent.is_dir() {
        return Err(CoreError::rule(
            "project.missing",
            request.parent.display().to_string(),
        ));
    }
    let target = target_of(request, &name);
    if fs::symlink_metadata(&target).is_ok() {
        return Err(CoreError::rule(
            "project.exists",
            target.display().to_string(),
        ));
    }
    let contents = contents(request, &name);
    Ok(CreatePlan {
        target,
        folders: contents.folders,
        files: contents.files.into_iter().map(|(path, _)| path).collect(),
    })
}

/// Creates the project. The folder must not exist; every file is written
/// with "create new", so nothing can be replaced.
/// `git init` on a branch named `main`, unless the person's Git config
/// names another first branch (`init.defaultBranch`), which is kept. Git
/// older than 2.28 has no `--initial-branch` and gets a plain `git init`.
fn git_init(program: &Path, folder: &Path) -> bool {
    let run = |args: &[&str]| {
        process::run(
            &Invocation::new(program)
                .args(args.iter().copied())
                .cwd(folder)
                .timeout(Duration::from_secs(20)),
        )
        .ok()
    };
    let configured = run(&["config", "--get", "init.defaultBranch"])
        .is_some_and(|out| out.success() && !out.stdout.trim().is_empty());
    if !configured
        && run(&["init", "--quiet", "--initial-branch=main"]).is_some_and(|out| out.success())
    {
        return true;
    }
    run(&["init", "--quiet"]).is_some_and(|out| out.success())
}

pub fn create(request: &CreateRequest, git: Option<&Path>) -> Result<Created> {
    let plan = plan(request)?;
    let name = names::validate_project_name(&request.name)?;
    if let Some(group) = plan.target.parent() {
        fs::create_dir_all(group)?;
    }
    fs::create_dir(&plan.target).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            CoreError::rule("project.exists", plan.target.display().to_string())
        }
        _ => CoreError::Io(e),
    })?;
    let contents = contents(request, &name);
    for folder in &contents.folders {
        safe::create_dirs(&plan.target, folder)?;
    }
    for (path, text) in &contents.files {
        safe::write_new(&plan.target, path, text.as_bytes())?;
    }
    let git_initialized = match (request.git_init, git) {
        (false, _) => None,
        (true, None) => Some(false),
        (true, Some(program)) => Some(git_init(program, &plan.target)),
    };
    Ok(Created {
        plan,
        git_initialized,
    })
}
