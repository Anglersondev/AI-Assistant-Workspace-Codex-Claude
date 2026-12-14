//! Installing, updating and removing RTK in the app's terminal. The interface
//! names an action; the program and arguments are chosen here from RTK's
//! current status (`aiw_core::integrations::rtk_setup::command_for`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use aiw_core::agents::launch::LaunchSpec;
use aiw_core::integrations::rtk::{self, RtkStatus};
use aiw_core::integrations::rtk_setup::{
    self, Installed, Manager, Outcome, Places, Seen, SetupAction, SetupError, UpdateCheck,
};
use aiw_core::tools::{self, ProbeState, Tool};
use serde::Serialize;
use tauri::State;
use tauri::ipc::Channel;

use super::CommandError;
use crate::terminal::{SessionInfo, TerminalEvent, Terminals};

impl From<SetupError> for CommandError {
    fn from(error: SetupError) -> Self {
        Self {
            code: error.code().into(),
            detail: error.to_string(),
        }
    }
}

/// Setup commands still running, with what the app saw before each one.
#[derive(Default, Clone)]
pub struct SetupRuns(Arc<Mutex<HashMap<u32, (SetupAction, Seen)>>>);

#[derive(Serialize)]
pub struct InstallOption {
    pub manager: Manager,
    pub command: String,
}

/// Everything the RTK panel shows: the status and how to install, update
/// or remove RTK, from one check.
#[derive(Serialize)]
pub struct SetupView {
    pub status: RtkStatus,
    pub installed: Option<Installed>,
    /// Package managers found on this system, with the official command.
    pub install: Vec<InstallOption>,
    pub update: Option<String>,
    pub uninstall: Option<String>,
    /// The README's `curl … | sh` line, to copy (macOS and Linux).
    pub script_command: Option<&'static str>,
    pub releases_url: &'static str,
}

fn view(status: RtkStatus) -> SetupView {
    let places = Places::from_env();
    let installed = rtk_setup::installed(&status, &places);
    SetupView {
        install: rtk_setup::available_managers()
            .into_iter()
            .map(|(manager, _)| InstallOption {
                manager,
                command: rtk_setup::install_command(manager).display(),
            })
            .collect(),
        update: installed
            .as_ref()
            .and_then(|i| rtk_setup::update_command(&i.method))
            .map(|c| c.display()),
        uninstall: installed
            .as_ref()
            .and_then(|i| rtk_setup::uninstall_command(&i.method))
            .map(|c| c.display()),
        installed,
        script_command: (!cfg!(windows)).then_some(rtk_setup::SCRIPT_COMMAND),
        releases_url: rtk_setup::RELEASES_URL,
        status,
    }
}

#[tauri::command]
pub async fn rtk_setup_view() -> Result<SetupView, CommandError> {
    Ok(tauri::async_runtime::spawn_blocking(|| view(rtk::status())).await?)
}

/// Reads RTK's release tags. Runs only when the person asks.
#[tauri::command]
pub async fn rtk_check_update() -> Result<UpdateCheck, CommandError> {
    tauri::async_runtime::spawn_blocking(|| {
        let git = tools::locate(Tool::Git).ok_or(CommandError {
            code: "rtk.no_git".into(),
            detail: "git was not found".into(),
        })?;
        let probe = tools::probe(Tool::Rtk);
        let version = match &probe.state {
            ProbeState::Found { version } => Some(version.as_str()),
            _ => None,
        };
        rtk_setup::check_latest(&git, version).map_err(|e| CommandError {
            code: e.code().into(),
            detail: e.to_string(),
        })
    })
    .await?
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn rtk_setup_start(
    action: SetupAction,
    manager: Option<Manager>,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
    runs: State<'_, SetupRuns>,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<SessionInfo, CommandError> {
    let (spec, before) = tauri::async_runtime::spawn_blocking(move || {
        let status = rtk::status();
        let (program, command) = rtk_setup::command_for(
            action,
            manager,
            &status,
            &rtk_setup::available_managers(),
            &Places::from_env(),
        )?;
        let spec = LaunchSpec {
            program,
            args: command.args,
            cwd: rtk::working_dir(),
            env: Vec::new(),
        };
        Ok::<_, CommandError>((spec, rtk_setup::seen(&status)))
    })
    .await??;
    let info = terminals
        .inner()
        .start(&spec, cols, rows, events)
        .map_err(|detail| CommandError {
            code: "terminal.start".into(),
            detail,
        })?;
    if let Ok(mut open) = runs.0.lock() {
        open.insert(info.id, (action, before));
    }
    Ok(info)
}

/// After the terminal command ends: checks RTK again and says what changed.
#[tauri::command]
pub async fn rtk_setup_finish(
    id: u32,
    exit: Option<u32>,
    runs: State<'_, SetupRuns>,
) -> Result<Outcome, CommandError> {
    let (action, before) = runs
        .0
        .lock()
        .ok()
        .and_then(|mut open| open.remove(&id))
        .ok_or(CommandError {
            code: "rtk.unknown_run".into(),
            detail: format!("no setup command {id}"),
        })?;
    Ok(tauri::async_runtime::spawn_blocking(move || {
        let after = rtk_setup::seen(&rtk::status());
        rtk_setup::outcome(action, exit, &before, &after)
    })
    .await?)
}
