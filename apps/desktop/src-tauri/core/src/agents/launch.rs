//! Builds the exact program and arguments for an agent session. Every value
//! must appear in the capabilities read from the installed CLI.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Agent;
use super::capabilities::{ClaudeCapabilities, CodexCapabilities, safe_token};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStart {
    New,
    ContinueLast,
    History,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkMode {
    /// Edits allowed, with the agent asking for approval as it does by default.
    Work,
    /// Read-only planning.
    Plan,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LaunchRequest {
    pub agent: Agent,
    pub project: PathBuf,
    pub start: SessionStart,
    pub mode: WorkMode,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
    /// Text of the first message. Passed as one argument, never through a shell.
    #[serde(default)]
    pub prompt: Option<String>,
    /// Saved account to run as (`accounts` module); `None` is the agent's
    /// default folder.
    #[serde(default)]
    pub account: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LaunchSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// Variables added for the session, such as an account's
    /// `CLAUDE_CONFIG_DIR`. Everything else is inherited.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, thiserror::Error)]
#[serde(tag = "code", content = "value", rename_all = "snake_case")]
pub enum LaunchError {
    #[error("project folder does not exist")]
    ProjectMissing,
    #[error("model is not offered by the installed CLI: {0}")]
    UnknownModel(String),
    #[error("effort level is not offered for this model: {0}")]
    UnknownEffort(String),
    #[error("this CLI version does not list the option needed: {0}")]
    Unsupported(String),
    #[error("a first message can only be sent with a new session")]
    PromptNeedsNewSession,
    #[error(
        "on Windows this agent is a .cmd script, which cannot receive these characters safely: {0}"
    )]
    UnsafeForCmdShim(String),
}

impl LaunchError {
    pub fn code(&self) -> &'static str {
        match self {
            LaunchError::ProjectMissing => "launch.project_missing",
            LaunchError::UnknownModel(_) => "launch.unknown_model",
            LaunchError::UnknownEffort(_) => "launch.unknown_effort",
            LaunchError::Unsupported(_) => "launch.unsupported",
            LaunchError::PromptNeedsNewSession => "launch.prompt_needs_new_session",
            LaunchError::UnsafeForCmdShim(_) => "launch.unsafe_for_cmd_shim",
        }
    }
}

/// Characters `cmd.exe` interprets even inside quotes.
const CMD_SPECIAL: &[char] = &['&', '|', '<', '>', '^', '%', '!', '"', '\n', '\r'];

/// On Windows, npm installs agents as `.cmd` scripts, which always run through
/// `cmd.exe`. A pseudo-terminal cannot use Rust's safe quoting for them, so
/// arguments with `cmd.exe` metacharacters are refused instead of risked.
/// Native `.exe` builds have no such limit.
pub fn check_cmd_shim(spec: &LaunchSpec) -> Result<(), LaunchError> {
    let is_script = spec
        .program
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    if !is_script {
        return Ok(());
    }
    match spec.args.iter().find(|a| a.contains(CMD_SPECIAL)) {
        Some(arg) => Err(LaunchError::UnsafeForCmdShim(
            arg.chars().take(80).collect(),
        )),
        None => Ok(()),
    }
}

const MAX_PROMPT: usize = 60 * 1024;

pub fn codex(
    request: &LaunchRequest,
    program: &Path,
    caps: &CodexCapabilities,
) -> Result<LaunchSpec, LaunchError> {
    let project = existing_folder(&request.project)?;
    check_prompt(request)?;
    if !caps.cd_flag {
        return Err(LaunchError::Unsupported("--cd".into()));
    }
    let sandbox = match request.mode {
        WorkMode::Work => "workspace-write",
        WorkMode::Plan => "read-only",
    };
    require_listed(&caps.sandbox_modes, sandbox, "--sandbox")?;
    require_listed(&caps.approval_policies, "on-request", "--ask-for-approval")?;

    let model = match request.model.as_deref().filter(|m| !m.is_empty()) {
        None => None,
        Some(id) => Some(
            caps.models
                .iter()
                .find(|m| m.id == id)
                .ok_or_else(|| LaunchError::UnknownModel(id.into()))?,
        ),
    };
    let effort = request.effort.as_deref().filter(|e| !e.is_empty());
    if let Some(level) = effort {
        let allowed = match model {
            Some(m) => m.efforts.iter().any(|e| e == level),
            // No model chosen: the level must work with every listed model.
            None => {
                !caps.models.is_empty()
                    && caps
                        .models
                        .iter()
                        .all(|m| m.efforts.iter().any(|e| e == level))
            }
        };
        if !allowed || !safe_token(level) {
            return Err(LaunchError::UnknownEffort(level.into()));
        }
        if !caps.config_override {
            return Err(LaunchError::Unsupported("-c model_reasoning_effort".into()));
        }
    }

    let mut args: Vec<String> = Vec::new();
    match request.start {
        SessionStart::New => {}
        SessionStart::ContinueLast => args.extend(["resume".into(), "--last".into()]),
        SessionStart::History => args.push("resume".into()),
    }
    args.extend(["--cd".into(), project.display().to_string()]);
    args.extend(["--ask-for-approval".into(), "on-request".into()]);
    args.extend(["--sandbox".into(), sandbox.into()]);
    if let Some(m) = model {
        args.extend(["--model".into(), m.id.clone()]);
    }
    if let Some(level) = effort {
        // docs/decisoes.md, D-04: -c is the only way this version takes it.
        args.extend(["-c".into(), format!("model_reasoning_effort=\"{level}\"")]);
    }
    if let Some(prompt) = request.prompt.as_deref().filter(|p| !p.is_empty()) {
        args.extend(["--".into(), prompt.into()]);
    }
    Ok(LaunchSpec {
        program: program.into(),
        args,
        cwd: project,
        env: Vec::new(),
    })
}

pub fn claude(
    request: &LaunchRequest,
    program: &Path,
    caps: &ClaudeCapabilities,
) -> Result<LaunchSpec, LaunchError> {
    let project = existing_folder(&request.project)?;
    check_prompt(request)?;
    let mut args: Vec<String> = Vec::new();
    match request.start {
        SessionStart::New => {}
        SessionStart::ContinueLast => args.push("--continue".into()),
        SessionStart::History => args.push("--resume".into()),
    }
    // docs/decisoes.md, D-05: no flag in Work mode, so the CLI's own default
    // and the person's settings apply.
    if request.mode == WorkMode::Plan {
        require_listed(&caps.permission_modes, "plan", "--permission-mode")?;
        args.extend(["--permission-mode".into(), "plan".into()]);
    }
    if let Some(model) = request.model.as_deref().filter(|m| !m.is_empty()) {
        // Aliases come from --help; a full model name cannot be listed, so it
        // is accepted only as a plain identifier.
        if !caps.model_aliases.iter().any(|a| a == model) && !safe_token(model) {
            return Err(LaunchError::UnknownModel(model.into()));
        }
        args.extend(["--model".into(), model.into()]);
    }
    if let Some(level) = request.effort.as_deref().filter(|e| !e.is_empty()) {
        if !caps.efforts.iter().any(|e| e == level) {
            return Err(LaunchError::UnknownEffort(level.into()));
        }
        args.extend(["--effort".into(), level.into()]);
    }
    if let Some(prompt) = request.prompt.as_deref().filter(|p| !p.is_empty()) {
        args.extend(["--".into(), prompt.into()]);
    }
    Ok(LaunchSpec {
        program: program.into(),
        args,
        cwd: project,
        env: Vec::new(),
    })
}

fn existing_folder(path: &Path) -> Result<PathBuf, LaunchError> {
    std::fs::canonicalize(path)
        .ok()
        .filter(|p| p.is_dir())
        .map(strip_verbatim)
        .ok_or(LaunchError::ProjectMissing)
}

/// On Windows `canonicalize` returns `\\?\C:\…`; agents expect `C:\…`.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let text = path.display().to_string();
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            if !rest.starts_with("UNC\\") {
                return PathBuf::from(rest);
            }
        }
    }
    path
}

fn check_prompt(request: &LaunchRequest) -> Result<(), LaunchError> {
    match request.prompt.as_deref() {
        Some(p) if !p.is_empty() && request.start != SessionStart::New => {
            Err(LaunchError::PromptNeedsNewSession)
        }
        Some(p) if p.len() > MAX_PROMPT => {
            Err(LaunchError::Unsupported("prompt longer than 60 KiB".into()))
        }
        _ => Ok(()),
    }
}

fn require_listed(values: &[String], wanted: &str, option: &str) -> Result<(), LaunchError> {
    if values.iter().any(|v| v == wanted) {
        Ok(())
    } else {
        Err(LaunchError::Unsupported(format!("{option} {wanted}")))
    }
}
