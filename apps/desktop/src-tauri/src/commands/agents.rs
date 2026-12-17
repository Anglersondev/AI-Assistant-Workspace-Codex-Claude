use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use aiw_core::accounts::{self, StoreError};
use aiw_core::agents::auth::AuthStatus;
use aiw_core::agents::launch::{self, LaunchRequest};
use aiw_core::agents::{self, Agent, Capabilities, CapabilityReport};
use aiw_core::external_terminal::{self, ExternalTerminal, Kind};
use aiw_core::paths;
use aiw_core::tools::{self, ProbeState, Tool};
use serde::Serialize;
use tauri::State;
use tauri::ipc::Channel;

use super::CommandError;
use crate::terminal::{SessionInfo, TerminalEvent, Terminals};

/// Key of a cached capability report: agent, version and account variables.
type CapabilityKey = (Agent, String, Vec<(String, String)>);

/// Capabilities per agent, version and account folder, so `--help` and the
/// model catalog are read once each.
#[derive(Default, Clone)]
pub struct CapabilityCache(Arc<Mutex<HashMap<CapabilityKey, CapabilityReport>>>);

impl From<StoreError> for CommandError {
    fn from(error: StoreError) -> Self {
        Self {
            code: error.code().into(),
            detail: error.to_string(),
        }
    }
}

/// The variables for `agent` under a saved account; nothing for the default.
pub fn account_env(
    account: Option<&str>,
    agent: Agent,
) -> Result<Vec<(String, String)>, CommandError> {
    match account.filter(|id| !id.is_empty()) {
        None => Ok(Vec::new()),
        Some(id) => Ok(accounts::Store::at_default()?.get(id)?.env(agent)),
    }
}

#[derive(Serialize)]
pub struct AgentAuth {
    pub agent: Agent,
    /// `None` when the CLI is not on `PATH`.
    pub auth: Option<AuthStatus>,
}

fn tool_of(agent: Agent) -> Tool {
    match agent {
        Agent::Codex => Tool::Codex,
        Agent::Claude => Tool::Claude,
    }
}

/// What identifies the program file a version was read from. An install or
/// update replaces the file, which changes at least one of these.
type FileMark = (PathBuf, Option<SystemTime>, u64);

fn file_mark(path: &Path) -> Option<FileMark> {
    // Follows links: npm installs the agent as a link to its script.
    let meta = std::fs::metadata(path).ok()?;
    Some((path.to_path_buf(), meta.modified().ok(), meta.len()))
}

/// How long a version is trusted without asking again. Version managers
/// (asdf, Volta) put a fixed launcher on `PATH`, so the file alone does not
/// always show an update; a short life keeps the answer honest there too.
const VERSION_LIFE: Duration = Duration::from_secs(30);

/// Versions already read, so the form's command preview does not start the
/// agent (`--version`) again for every change. Only good answers are kept.
static VERSIONS: Mutex<Vec<(FileMark, Instant, String)>> = Mutex::new(Vec::new());

fn remembered_version(mark: &FileMark) -> Option<String> {
    let versions = VERSIONS.lock().ok()?;
    versions
        .iter()
        .find(|(known, read, _)| known == mark && read.elapsed() < VERSION_LIFE)
        .map(|(_, _, version)| version.clone())
}

fn remember_version(mark: FileMark, version: &str) {
    if let Ok(mut versions) = VERSIONS.lock() {
        versions.retain(|(known, _, _)| known.0 != mark.0);
        versions.push((mark, Instant::now(), version.to_string()));
    }
}

pub fn located(agent: Agent) -> Result<(PathBuf, String), CommandError> {
    let tool = tool_of(agent);
    let mark = tools::locate(tool).and_then(|path| file_mark(&path));
    if let Some(mark) = &mark
        && let Some(version) = remembered_version(mark)
    {
        return Ok((mark.0.clone(), version));
    }
    let probe = tools::probe(tool);
    match (probe.path, probe.state) {
        (Some(path), ProbeState::Found { version }) => {
            if let Some(mark) = mark.filter(|mark| mark.0 == path) {
                remember_version(mark, &version);
            }
            Ok((path, version))
        }
        (Some(_), ProbeState::Unreadable { detail }) => Err(CommandError {
            code: "agent.unreadable".into(),
            detail,
        }),
        _ => Err(CommandError {
            code: "agent.missing".into(),
            detail: agent.program_name().into(),
        }),
    }
}

/// Sign-in state of both agents, read with their own status commands, in
/// parallel. Versions come from `probe_tools`, so `--version` is not run twice.
/// `account` reads a saved account's folders instead of the default ones.
#[tauri::command]
pub async fn agents_auth(account: Option<String>) -> Result<Vec<AgentAuth>, CommandError> {
    let envs = [
        (Agent::Codex, account_env(account.as_deref(), Agent::Codex)?),
        (
            Agent::Claude,
            account_env(account.as_deref(), Agent::Claude)?,
        ),
    ];
    let handles: Vec<_> = envs
        .into_iter()
        .map(|(agent, env)| {
            tauri::async_runtime::spawn_blocking(move || AgentAuth {
                agent,
                auth: tools::locate(tool_of(agent))
                    .map(|path| agents::auth_status(agent, &path, &env)),
            })
        })
        .collect();
    let mut states = Vec::new();
    for handle in handles {
        states.push(handle.await?);
    }
    Ok(states)
}

fn capabilities_for(
    agent: Agent,
    env: &[(String, String)],
    cache: &CapabilityCache,
) -> Result<(PathBuf, CapabilityReport), CommandError> {
    let (path, version) = located(agent)?;
    let key = (agent, version, env.to_vec());
    if let Some(found) = cache.0.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return Ok((path, found));
    }
    let report = agents::read_capabilities(agent, &path, env);
    if let Ok(mut map) = cache.0.lock() {
        map.insert(key, report.clone());
    }
    Ok((path, report))
}

#[tauri::command]
pub async fn agent_capabilities(
    agent: Agent,
    account: Option<String>,
    cache: State<'_, CapabilityCache>,
) -> Result<CapabilityReport, CommandError> {
    // Reading --help and the catalog can take seconds; keep it off the async threads.
    let cache = cache.inner().clone();
    let (_, report) = tauri::async_runtime::spawn_blocking(move || {
        let env = account_env(account.as_deref(), agent)?;
        capabilities_for(agent, &env, &cache)
    })
    .await??;
    Ok(report)
}

fn plan(
    request: &LaunchRequest,
    cache: &CapabilityCache,
) -> Result<launch::LaunchSpec, CommandError> {
    let env = account_env(request.account.as_deref(), request.agent)?;
    let (program, report) = capabilities_for(request.agent, &env, cache)?;
    match (&request.agent, &report.capabilities) {
        (Agent::Codex, Capabilities::Codex(caps)) => launch::codex(request, &program, caps),
        (Agent::Claude, Capabilities::Claude(caps)) => launch::claude(request, &program, caps),
        _ => {
            return Err(CommandError {
                code: "internal".into(),
                detail: "capabilities of the other agent".into(),
            });
        }
    }
    .and_then(|spec| launch::check_cmd_shim(&spec).map(|_| spec))
    .map(|spec| launch::LaunchSpec { env, ..spec })
    .map_err(|e| CommandError {
        code: e.code().into(),
        detail: e.to_string(),
    })
}

/// The exact program and arguments a session would run, shown before it starts.
#[tauri::command]
pub async fn plan_session(
    request: LaunchRequest,
    cache: State<'_, CapabilityCache>,
) -> Result<launch::LaunchSpec, CommandError> {
    let cache = cache.inner().clone();
    tauri::async_runtime::spawn_blocking(move || plan(&request, &cache)).await?
}

#[tauri::command]
pub async fn start_session(
    request: LaunchRequest,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
    cache: State<'_, CapabilityCache>,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<SessionInfo, CommandError> {
    let cache = cache.inner().clone();
    let spec = tauri::async_runtime::spawn_blocking(move || plan(&request, &cache)).await??;
    terminals
        .inner()
        .start(&spec, cols, rows, events)
        .map_err(|detail| CommandError {
            code: "terminal.start".into(),
            detail,
        })
}

#[tauri::command]
pub fn terminal_write(
    id: u32,
    data: String,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<(), CommandError> {
    terminals.write(id, &data).map_err(|detail| CommandError {
        code: "terminal.write".into(),
        detail,
    })
}

#[tauri::command]
pub fn terminal_resize(
    id: u32,
    cols: u16,
    rows: u16,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<(), CommandError> {
    terminals
        .resize(id, cols, rows)
        .map_err(|detail| CommandError {
            code: "terminal.resize".into(),
            detail,
        })
}

#[tauri::command]
pub fn terminal_close(id: u32, terminals: State<'_, Arc<Terminals>>) -> Result<(), CommandError> {
    terminals.close(id).map_err(|detail| CommandError {
        code: "terminal.close".into(),
        detail,
    })
}

/// The system terminal sessions can open in, if this computer has one.
#[tauri::command]
pub fn external_terminal() -> Option<ExternalTerminal> {
    external_terminal::describe()
}

/// Opens the planned session in the system terminal instead of the app.
/// `profile` is a Terminal profile name on macOS; `None` keeps Terminal's
/// default.
#[tauri::command]
pub async fn open_in_system_terminal(
    request: LaunchRequest,
    profile: Option<String>,
    cache: State<'_, CapabilityCache>,
) -> Result<Kind, CommandError> {
    let cache = cache.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let spec = plan(&request, &cache)?;
        let profile = profile.filter(|p| !p.trim().is_empty());
        Ok(external_terminal::open(
            &spec,
            profile.as_deref(),
            &paths::launch_dir()?,
        )?)
    })
    .await?
}

/// Terminal's profiles on macOS (the first call asks for permission to
/// control Terminal).
#[tauri::command]
pub async fn terminal_profiles() -> Result<Vec<String>, CommandError> {
    tauri::async_runtime::spawn_blocking(|| {
        if !cfg!(target_os = "macos") {
            return Ok(Vec::new());
        }
        Ok(external_terminal::mac_profiles()?)
    })
    .await?
}

#[cfg(test)]
mod tests {
    use super::{file_mark, remember_version, remembered_version};

    #[test]
    fn a_version_is_remembered_until_the_program_file_changes() {
        let dir = std::env::temp_dir().join(format!("aiw-version-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("codex");
        std::fs::write(&program, b"v1").unwrap();
        let mark = file_mark(&program).unwrap();
        assert_eq!(remembered_version(&mark), None);
        remember_version(mark.clone(), "codex-cli 1.0.0");
        assert_eq!(
            remembered_version(&file_mark(&program).unwrap()).as_deref(),
            Some("codex-cli 1.0.0")
        );
        // An update replaces the file: the old answer no longer applies.
        std::fs::write(&program, b"version 2").unwrap();
        assert_eq!(remembered_version(&file_mark(&program).unwrap()), None);
        assert!(file_mark(&dir.join("missing")).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
