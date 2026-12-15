//! The Diagnostics page and update checks. Every check here runs only when
//! the person presses its button; nothing is contacted at start-up.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use aiw_core::agents::Agent;
use aiw_core::agents::launch::LaunchSpec;
use aiw_core::diagnostics::{self, ClaudeDoctor, CodexDoctor, ReportInput, SystemInfo};
use aiw_core::integrations::rtk_setup::{self, Outcome, Seen, SetupAction};
use aiw_core::releases::{self, LookupError, Source, Version};
use aiw_core::tools::{self, ProbeState, Tool};
use serde::{Deserialize, Serialize};
use tauri::State;
use tauri::ipc::Channel;

use super::CommandError;
use super::agents::{account_env, located};
use crate::terminal::{SessionInfo, TerminalEvent, Terminals};

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work).await?
}

#[derive(Serialize)]
pub struct SystemView {
    #[serde(flatten)]
    pub system: SystemInfo,
    /// The app's data folder, shown with a button that opens it.
    pub data_dir: Option<String>,
}

#[tauri::command]
pub async fn diagnostics_system() -> Result<SystemView, CommandError> {
    blocking(|| {
        Ok(SystemView {
            system: diagnostics::system_info(),
            data_dir: aiw_core::paths::data_dir()
                .ok()
                .map(|p| p.display().to_string()),
        })
    })
    .await
}

/// `codex doctor --json` for the default or a saved account.
#[tauri::command]
pub async fn codex_doctor(account: Option<String>) -> Result<CodexDoctor, CommandError> {
    blocking(move || {
        let (program, _) = located(Agent::Codex)?;
        let env = account_env(account.as_deref(), Agent::Codex)?;
        Ok(diagnostics::run_codex_doctor(&program, &env)?)
    })
    .await
}

/// `claude doctor` for the default or a saved account.
#[tauri::command]
pub async fn claude_doctor(account: Option<String>) -> Result<ClaudeDoctor, CommandError> {
    blocking(move || {
        let (program, _) = located(Agent::Claude)?;
        let env = account_env(account.as_deref(), Agent::Claude)?;
        Ok(diagnostics::run_claude_doctor(&program, &env)?)
    })
    .await
}

fn build_report(input: ReportInput, generated_at: String) -> String {
    let probes: Vec<_> = Tool::ALL.into_iter().map(tools::probe).collect();
    diagnostics::report(&input, &probes, &generated_at)
}

/// The report, already cleaned, to show before it is copied.
#[tauri::command]
pub async fn diagnostics_report(
    input: ReportInput,
    generated_at: String,
) -> Result<String, CommandError> {
    blocking(move || Ok(build_report(input, generated_at))).await
}

/// Builds the report again and writes it where the person chose, so only
/// cleaned text is ever written.
#[tauri::command]
pub async fn diagnostics_save(
    path: PathBuf,
    input: ReportInput,
    generated_at: String,
) -> Result<(), CommandError> {
    blocking(move || {
        let text = build_report(input, generated_at);
        Ok(diagnostics::save_report(&path, &text)?)
    })
    .await
}

/// Opens the app's data folder in Finder, Explorer or the file manager.
#[tauri::command]
pub async fn data_reveal() -> Result<(), CommandError> {
    blocking(|| {
        let dir = aiw_core::paths::data_dir()?;
        std::fs::create_dir_all(&dir).map_err(aiw_core::CoreError::Io)?;
        Ok(aiw_core::links::reveal(&dir)?)
    })
    .await
}

// ---------------------------------------------------------------------------
// Updates

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateTarget {
    Codex,
    Claude,
    App,
}

#[derive(Serialize)]
pub struct UpdateView {
    pub installed: Option<Version>,
    pub latest: Option<Version>,
    pub update_available: bool,
    /// The repository lists no release tag.
    pub no_release: bool,
}

fn source(target: UpdateTarget) -> Source {
    match target {
        UpdateTarget::Codex => releases::CODEX,
        UpdateTarget::Claude => releases::CLAUDE,
        UpdateTarget::App => releases::APP,
    }
}

fn installed(target: UpdateTarget) -> Option<Version> {
    let tool = match target {
        UpdateTarget::Codex => Tool::Codex,
        UpdateTarget::Claude => Tool::Claude,
        UpdateTarget::App => return releases::parse_version(env!("CARGO_PKG_VERSION")),
    };
    match tools::probe(tool).state {
        ProbeState::Found { version } => releases::parse_version(&version),
        _ => None,
    }
}

/// The newest release in the project's own repository, read with
/// `git ls-remote` (no account, nothing about the person is sent).
#[tauri::command]
pub async fn updates_check(target: UpdateTarget) -> Result<UpdateView, CommandError> {
    blocking(move || {
        let git = tools::locate(Tool::Git).ok_or(CommandError {
            code: "update.no_git".into(),
            detail: "git".into(),
        })?;
        let installed = installed(target);
        match releases::latest(&git, source(target)) {
            Ok(latest) => {
                let check = releases::UpdateCheck::new(installed, latest);
                Ok(UpdateView {
                    installed,
                    latest: Some(latest),
                    update_available: check.update_available,
                    no_release: false,
                })
            }
            Err(LookupError::NoRelease) => Ok(UpdateView {
                installed,
                latest: None,
                update_available: false,
                no_release: true,
            }),
            Err(LookupError::Failed(detail)) => Err(CommandError {
                code: "update.check_failed".into(),
                detail,
            }),
            Err(LookupError::Core(e)) => Err(e.into()),
        }
    })
    .await
}

/// Agent updates still running, with the version seen before each one.
#[derive(Default, Clone)]
pub struct UpdateRuns(Arc<Mutex<HashMap<u32, (Agent, Seen)>>>);

fn seen(agent: Agent) -> Seen {
    let tool = match agent {
        Agent::Codex => Tool::Codex,
        Agent::Claude => Tool::Claude,
    };
    let probe = tools::probe(tool);
    let version = match probe.state {
        ProbeState::Found { version } => Some(version),
        _ => None,
    };
    Seen {
        confirmed: version.is_some(),
        path: probe.path,
        version,
    }
}

/// Runs the agent's own update command (`codex update`, `claude update`) in
/// a terminal inside the dialog, so every line and question is visible.
#[tauri::command]
pub async fn agent_update_start(
    agent: Agent,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
    runs: State<'_, UpdateRuns>,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<SessionInfo, CommandError> {
    let (spec, before) = blocking(move || {
        let (program, _) = located(agent)?;
        let cwd = diagnostics::neutral_dir().ok_or(CommandError {
            code: "internal".into(),
            detail: "no home folder".into(),
        })?;
        Ok((
            LaunchSpec {
                program,
                args: vec!["update".into()],
                cwd,
                env: Vec::new(),
            },
            seen(agent),
        ))
    })
    .await?;
    let info = terminals
        .inner()
        .start(&spec, cols, rows, events)
        .map_err(|detail| CommandError {
            code: "terminal.start".into(),
            detail,
        })?;
    if let Ok(mut open) = runs.0.lock() {
        open.insert(info.id, (agent, before));
    }
    Ok(info)
}

/// After the update ends: `--version` is read again and decides the result,
/// never the exit code alone.
#[tauri::command]
pub async fn agent_update_finish(
    id: u32,
    exit: Option<u32>,
    runs: State<'_, UpdateRuns>,
) -> Result<Outcome, CommandError> {
    let (agent, before) = runs
        .0
        .lock()
        .ok()
        .and_then(|mut open| open.remove(&id))
        .ok_or(CommandError {
            code: "update.unknown_run".into(),
            detail: format!("no update {id}"),
        })?;
    blocking(move || {
        Ok(rtk_setup::outcome(
            SetupAction::Update,
            exit,
            &before,
            &seen(agent),
        ))
    })
    .await
}
