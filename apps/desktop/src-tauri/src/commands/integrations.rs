//! RTK status and per-agent changes. A change is two calls: `rtk_plan` runs
//! RTK's own preview and returns what will happen; `rtk_apply` runs it only
//! after the person authorized that exact plan.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use aiw_core::agents::Agent;
use aiw_core::backup::{self, BackupInfo, RestoreReport};
use aiw_core::integrations::rtk::{self, ApplyReport, HookAction, HookPlan, RtkError, RtkStatus};
use aiw_core::paths;
use aiw_core::tools::{self, ProbeState, Tool};
use serde::Serialize;
use tauri::State;

use aiw_core::accounts::Store;

use super::CommandError;
use super::agents::account_env;

/// Plans shown to the person and not yet applied or cancelled.
#[derive(Default, Clone)]
pub struct Plans {
    next: Arc<AtomicU64>,
    open: Arc<Mutex<HashMap<u64, HookPlan>>>,
}

const MAX_OPEN_PLANS: usize = 8;

impl From<RtkError> for CommandError {
    fn from(error: RtkError) -> Self {
        Self {
            code: error.code().into(),
            detail: error.to_string(),
        }
    }
}

#[derive(Serialize)]
pub struct PlannedFile {
    pub path: PathBuf,
    pub existed: bool,
    pub size: u64,
}

/// What the person sees before authorizing.
#[derive(Serialize)]
pub struct PlanView {
    pub id: u64,
    pub agent: Agent,
    pub action: HookAction,
    /// Program and arguments, exactly as they will run.
    pub command: Vec<String>,
    /// RTK's own `--dry-run` output.
    pub preview: String,
    pub files: Vec<PlannedFile>,
}

/// RTK's state; with `account`, each hook as that account's folders have it.
#[tauri::command]
pub async fn rtk_status(account: Option<String>) -> Result<RtkStatus, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let claude = account_env(account.as_deref(), Agent::Claude)?;
        let codex = account_env(account.as_deref(), Agent::Codex)?;
        Ok(rtk::status_as(
            tools::probe(Tool::Rtk),
            &rtk::working_dir(),
            &move |agent| match agent {
                Agent::Claude => claude.clone(),
                Agent::Codex => codex.clone(),
            },
        ))
    })
    .await?
}

/// The configuration folder RTK writes for `agent` under `account`.
fn config_dir_for(account: Option<&str>, agent: Agent) -> Result<PathBuf, CommandError> {
    let missing = || CommandError {
        code: "rtk.no_config_dir".into(),
        detail: format!("no configuration folder for {}", agent.program_name()),
    };
    match account.filter(|id| !id.is_empty()) {
        None => rtk::agent_config_dir(agent).ok_or_else(missing),
        Some(id) => Store::at_default()?
            .get(id)?
            .dir(agent)
            .map(PathBuf::from)
            .ok_or_else(missing),
    }
}

#[tauri::command]
pub async fn rtk_plan(
    agent: Agent,
    action: HookAction,
    account: Option<String>,
    plans: State<'_, Plans>,
) -> Result<PlanView, CommandError> {
    let plans = plans.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let probe = tools::probe(Tool::Rtk);
        let program = match (&probe.path, &probe.state) {
            (Some(path), ProbeState::Found { .. }) => path.clone(),
            _ => return Err(RtkError::Missing.into()),
        };
        // Same check as the status: never run `init` on another program called rtk.
        let cwd = rtk::working_dir();
        match rtk::status_of(probe, &cwd).identity {
            Some(rtk::Identity::Confirmed) => {}
            Some(rtk::Identity::NotRtk { detail }) => return Err(RtkError::NotRtk(detail).into()),
            None => return Err(RtkError::Missing.into()),
        }
        let config_dir = config_dir_for(account.as_deref(), agent)?;
        let env = account_env(account.as_deref(), agent)?;
        let plan = rtk::plan_as(&program, agent, action, &config_dir, &cwd, &env)?;
        let id = plans.next.fetch_add(1, Ordering::Relaxed) + 1;
        let view = PlanView {
            id,
            agent,
            action,
            command: plan
                .env
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .chain(std::iter::once(plan.program.display().to_string()))
                .chain(plan.args.iter().cloned())
                .collect(),
            preview: plan.preview.clone(),
            files: plan
                .files
                .iter()
                .map(|f| PlannedFile {
                    path: f.path.clone(),
                    existed: f.content.is_some(),
                    size: f.content.as_ref().map_or(0, |c| c.len() as u64),
                })
                .collect(),
        };
        let mut open = plans.open.lock().map_err(|_| CommandError {
            code: "internal".into(),
            detail: "plan store poisoned".into(),
        })?;
        if open.len() >= MAX_OPEN_PLANS {
            if let Some(oldest) = open.keys().min().copied() {
                open.remove(&oldest);
            }
        }
        open.insert(id, plan);
        Ok(view)
    })
    .await?
}

#[tauri::command]
pub async fn rtk_apply(id: u64, plans: State<'_, Plans>) -> Result<ApplyReport, CommandError> {
    let plan = plans
        .open
        .lock()
        .ok()
        .and_then(|mut open| open.remove(&id))
        .ok_or(CommandError {
            code: "rtk.unknown_plan".into(),
            detail: format!("no open preview {id}"),
        })?;
    tauri::async_runtime::spawn_blocking(move || {
        let root = paths::backups_dir()?;
        Ok(rtk::apply(&plan, &root)?)
    })
    .await?
}

#[tauri::command]
pub fn rtk_cancel(id: u64, plans: State<'_, Plans>) {
    if let Ok(mut open) = plans.open.lock() {
        open.remove(&id);
    }
}

#[tauri::command]
pub async fn backups_list() -> Result<Vec<BackupInfo>, CommandError> {
    tauri::async_runtime::spawn_blocking(|| Ok(backup::list(&paths::backups_dir()?))).await?
}

#[tauri::command]
pub async fn backup_restore(id: String) -> Result<RestoreReport, CommandError> {
    tauri::async_runtime::spawn_blocking(move || Ok(backup::restore(&paths::backups_dir()?, &id)?))
        .await?
}
