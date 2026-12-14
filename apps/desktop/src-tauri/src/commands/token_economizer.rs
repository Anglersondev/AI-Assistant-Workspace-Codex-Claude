//! TokenEconomizer panel: state, per-project settings and the official
//! install, update and removal steps (D-23). The interface names an action,
//! an agent, an account and a project; programs and arguments are chosen here.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use aiw_core::agents::Agent;
use aiw_core::agents::launch::LaunchSpec;
use aiw_core::integrations::rtk;
use aiw_core::integrations::token_economizer::{
    self as te, CloneState, Context, Mechanism, Mechanisms, PlanError, PluginState, Profile,
    Python, RepoStatus, Seen, Step, TeAction, TeOutcome, TestedRange,
};
use aiw_core::process::{self, Invocation};
use aiw_core::tools::{self, Tool};
use serde::{Deserialize, Serialize};
use tauri::State;
use tauri::ipc::Channel;

use super::CommandError;
use super::agents::{account_env, located};
use crate::terminal::{SessionInfo, TerminalEvent, Terminals};

impl From<PlanError> for CommandError {
    fn from(error: PlanError) -> Self {
        Self {
            code: error.code().into(),
            detail: error.to_string(),
        }
    }
}

fn te_error(code: &str) -> impl Fn(String) -> CommandError + '_ {
    move |detail| CommandError {
        code: code.into(),
        detail,
    }
}

fn clone_path() -> Result<PathBuf, CommandError> {
    Ok(te::clone_dir(&aiw_core::paths::data_dir()?))
}

fn clone_state(clone: &Path) -> CloneState {
    match tools::locate(Tool::Git) {
        Some(git) => te::read_clone(&git, clone),
        None if clone.exists() => CloneState::Other {
            detail: "git was not found".into(),
        },
        None => CloneState::Missing,
    }
}

#[derive(Serialize)]
pub struct AgentView {
    pub agent: Agent,
    /// `None` when the CLI is not installed.
    pub version: Option<String>,
    pub plugin: Option<PluginState>,
    pub tested: Option<TestedRange>,
    /// Whether the installed version is inside the range the plugin was tested with.
    pub within_tested: Option<bool>,
}

#[derive(Serialize)]
pub struct ProfileView {
    pub profile: Profile,
    pub values: Mechanisms,
    /// Mechanisms whose value in this profile calls a model.
    pub calls_model: Vec<Mechanism>,
}

#[derive(Serialize)]
pub struct TeView {
    pub python: Option<Python>,
    pub git: bool,
    pub clone_dir: String,
    pub clone: CloneState,
    pub agents: Vec<AgentView>,
    pub doctor: Option<Vec<(String, String)>>,
    pub profiles: Vec<ProfileView>,
    /// Every accepted value of each mechanism, and which ones call a model.
    pub values: Vec<(Mechanism, Vec<(&'static str, bool)>)>,
}

fn profiles() -> Vec<ProfileView> {
    Profile::ALL
        .into_iter()
        .map(|profile| {
            let values = profile.mechanisms();
            ProfileView {
                profile,
                calls_model: Mechanism::ALL
                    .into_iter()
                    .filter(|m| m.calls_model(values.get(*m)))
                    .collect(),
                values,
            }
        })
        .collect()
}

fn agent_view(
    agent: Agent,
    account: Option<&str>,
    clone: &Path,
    readme: Option<&str>,
) -> AgentView {
    let tested = readme.and_then(|r| te::tested_range(r, agent));
    let Ok((program, version_line)) = located(agent) else {
        return AgentView {
            agent,
            version: None,
            plugin: None,
            tested,
            within_tested: None,
        };
    };
    let version = te::version_in(&version_line);
    let plugin = match account_env(account, agent) {
        Ok(env) => te::plugin_state(agent, &program, &env, clone),
        Err(error) => PluginState::Unknown {
            detail: error.detail,
        },
    };
    AgentView {
        within_tested: match (&version, &tested) {
            (Some(v), Some(range)) => Some(te::within(v, range)),
            _ => None,
        },
        agent,
        version: version.or(Some(version_line)),
        plugin: Some(plugin),
        tested,
    }
}

/// Everything the panel shows, read in parallel off the main thread.
#[tauri::command]
pub async fn te_view(account: Option<String>) -> Result<TeView, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let clone = clone_path()?;
        let state = clone_state(&clone);
        let official = matches!(state, CloneState::Official { .. });
        let readme = official
            .then(|| std::fs::read_to_string(clone.join("README.md")).ok())
            .flatten();
        let (python, agents) = std::thread::scope(|scope| {
            let python = scope.spawn(te::find_python);
            let agents: Vec<_> = [Agent::Claude, Agent::Codex]
                .into_iter()
                .map(|agent| {
                    let (clone, readme, account) = (&clone, readme.as_deref(), account.as_deref());
                    scope.spawn(move || agent_view(agent, account, clone, readme))
                })
                .collect();
            (
                python.join().ok().flatten(),
                agents
                    .into_iter()
                    .filter_map(|h| h.join().ok())
                    .collect::<Vec<_>>(),
            )
        });
        let doctor = (official && python.as_ref().is_some_and(|p| p.ok))
            .then(|| te::doctor(&clone, &rtk::working_dir(), &[]).ok())
            .flatten();
        Ok(TeView {
            python,
            git: tools::locate(Tool::Git).is_some(),
            clone_dir: clone.display().to_string(),
            clone: state,
            agents,
            doctor,
            profiles: profiles(),
            values: Mechanism::ALL
                .into_iter()
                .map(|m| {
                    (
                        m,
                        m.values().iter().map(|v| (*v, m.calls_model(v))).collect(),
                    )
                })
                .collect(),
        })
    })
    .await?
}

#[derive(Serialize)]
pub struct ProjectView {
    pub status: Option<RepoStatus>,
    pub status_error: Option<String>,
    pub mechanisms: Option<Mechanisms>,
    pub profile: Option<Profile>,
    pub microskills: Option<String>,
}

fn official_clone() -> Result<PathBuf, CommandError> {
    let clone = clone_path()?;
    match clone_state(&clone) {
        CloneState::Official { .. } => Ok(clone),
        CloneState::Missing => Err(PlanError::NotCloned.into()),
        CloneState::Other { .. } => Err(PlanError::NotOfficial.into()),
    }
}

fn project_dir(project: &str) -> Result<PathBuf, CommandError> {
    let path = PathBuf::from(project);
    if project.is_empty() || !path.is_absolute() || !path.is_dir() {
        return Err(PlanError::NoProject.into());
    }
    Ok(path)
}

/// What the plugin learned and did in one project, as one agent sees it.
#[tauri::command]
pub async fn te_project(
    project: String,
    agent: Agent,
    account: Option<String>,
) -> Result<ProjectView, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let clone = official_clone()?;
        let folder = project_dir(&project)?;
        let env = account_env(account.as_deref(), agent)?;
        let (status, config, microskills) = std::thread::scope(|scope| {
            let status = scope.spawn(|| te::status(&clone, agent, &folder, &env));
            let config = scope.spawn(|| te::config(&clone, &folder, &env));
            let micro = scope.spawn(|| te::microskills_text(&clone, agent, &folder, &env));
            (
                status.join().unwrap_or_else(|_| Err("stopped".into())),
                config.join().unwrap_or_else(|_| Err("stopped".into())),
                micro.join().unwrap_or_else(|_| Err("stopped".into())),
            )
        });
        let mechanisms = config.ok();
        Ok(ProjectView {
            profile: mechanisms.as_ref().and_then(Profile::of),
            mechanisms,
            status_error: status.as_ref().err().cloned(),
            status: status.ok(),
            microskills: microskills.ok().map(|t| t.trim().to_string()),
        })
    })
    .await?
}

/// Sets mechanisms for one project (or every project with `global`) and
/// returns what `te config show` says afterwards.
#[tauri::command]
pub async fn te_set_config(
    project: String,
    values: Vec<(Mechanism, String)>,
    global: bool,
) -> Result<Mechanisms, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let clone = official_clone()?;
        let folder = project_dir(&project)?;
        te::config_set_args(&values, global).map_err(|e| CommandError {
            code: "te.bad_value".into(),
            detail: e.to_string(),
        })?;
        te::apply_config(&clone, &folder, &values, global, &[]).map_err(te_error("te.config"))
    })
    .await?
}

#[derive(Serialize)]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
}

/// Compares the clone with the official repository. Runs only when asked.
#[tauri::command]
pub async fn te_check_update() -> Result<UpdateCheck, CommandError> {
    tauri::async_runtime::spawn_blocking(|| {
        let clone = clone_path()?;
        let CloneState::Official { commit } = clone_state(&clone) else {
            return Err(PlanError::NotCloned.into());
        };
        let git = tools::locate(Tool::Git).ok_or(PlanError::NoGit)?;
        let call = Invocation::new(git)
            .args(["ls-remote", te::REPO_URL, "HEAD"])
            .timeout(std::time::Duration::from_secs(30));
        let out = process::run(&call)?;
        let latest = te::parse_ls_remote_head(&out.stdout).ok_or(CommandError {
            code: "te.check_failed".into(),
            detail: out.stderr.trim().chars().take(300).collect(),
        })?;
        Ok(UpdateCheck {
            current: commit,
            latest,
        })
    })
    .await?
}

// ---------------------------------------------------------------------------
// Plans: the steps of one action, run one by one in the app's terminal

struct Plan {
    action: TeAction,
    /// The account's folder to make before the first step of an install, as
    /// saving the account does: Codex refuses a `CODEX_HOME` that is missing.
    prepare: Option<PathBuf>,
    agent: Agent,
    program: PathBuf,
    env: Vec<(String, String)>,
    project: Option<PathBuf>,
    steps: Vec<Step>,
    before: Seen,
}

#[derive(Default, Clone)]
pub struct TePlans(Arc<Mutex<HashMap<u32, Plan>>>, Arc<AtomicU32>);

#[derive(Deserialize)]
pub struct PlanRequest {
    pub action: TeAction,
    pub agent: Agent,
    pub account: Option<String>,
    pub project: Option<String>,
}

#[derive(Serialize)]
pub struct PlanView {
    pub id: u32,
    pub steps: Vec<String>,
}

fn seen(
    agent: Agent,
    program: &Path,
    env: &[(String, String)],
    clone: &Path,
    project: Option<&Path>,
) -> Seen {
    let commit = match clone_state(clone) {
        CloneState::Official { commit } => Some(commit),
        _ => None,
    };
    let cloned = commit.is_some();
    Seen {
        plugin: te::plugin_state(agent, program, env, clone),
        catalog: cloned
            .then(|| te::doctor(clone, &rtk::working_dir(), env).ok())
            .flatten()
            .and_then(|d| te::catalog_present(&d)),
        applied: match (cloned, project) {
            (true, Some(folder)) => te::status(clone, agent, folder, env)
                .ok()
                .map(|s| s.applied.len()),
            _ => None,
        },
        commit,
    }
}

/// Builds the steps for an action from the current state, and keeps them so
/// that only these steps can run.
#[tauri::command]
pub async fn te_plan(
    request: PlanRequest,
    plans: State<'_, TePlans>,
) -> Result<PlanView, CommandError> {
    let plan = tauri::async_runtime::spawn_blocking(move || {
        let PlanRequest {
            action,
            agent,
            account,
            project,
        } = request;
        let clone = clone_path()?;
        let state = clone_state(&clone);
        let (program, _) = located(agent)?;
        let env = account_env(account.as_deref(), agent)?;
        let git = tools::locate(Tool::Git);
        let home = rtk::working_dir();
        let project = project.as_deref().map(project_dir).transpose()?;
        let python_ok = te::find_python().is_some_and(|p| p.ok);
        if matches!(
            action,
            TeAction::Install
                | TeAction::RefreshCatalog
                | TeAction::Restore
                | TeAction::ApplyProposal
        ) && !python_ok
        {
            return Err(CommandError {
                code: "te.no_python".into(),
                detail: "Python 3.10 or newer was not found".into(),
            });
        }
        let ctx = Context {
            agent,
            agent_program: &program,
            git: git.as_deref(),
            clone: &clone,
            cloned: matches!(state, CloneState::Official { .. }),
            home: &home,
            env: &env,
        };
        let steps = match action {
            TeAction::Install => te::install_steps(&ctx, &state)?,
            TeAction::Update => te::update_steps(&ctx, &state)?,
            TeAction::Uninstall => {
                let restore = if ctx.cloned && python_ok {
                    te::repos_json(&clone, &env)
                        .map(|json| te::pruned_folders(&json, agent))
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                te::uninstall_steps(&ctx, &restore)
            }
            TeAction::RefreshCatalog => te::refresh_catalog_steps(&ctx)?,
            TeAction::Restore => te::restore_steps(&ctx, project.as_deref())?,
            TeAction::ApplyProposal => te::apply_proposal_steps(&ctx, project.as_deref())?,
        };
        let before = seen(agent, &program, &env, &clone, project.as_deref());
        let prepare = (action == TeAction::Install)
            .then(|| te::account_folder(&env).map(Path::to_path_buf))
            .flatten();
        Ok::<_, CommandError>(Plan {
            action,
            prepare,
            agent,
            program,
            env,
            project,
            steps,
            before,
        })
    })
    .await??;
    let id = plans.1.fetch_add(1, Ordering::Relaxed) + 1;
    let view = PlanView {
        id,
        steps: plan.steps.iter().map(Step::display).collect(),
    };
    if let Ok(mut open) = plans.0.lock() {
        open.insert(id, plan);
    }
    Ok(view)
}

fn unknown_plan(id: u32) -> CommandError {
    CommandError {
        code: "te.unknown_plan".into(),
        detail: format!("no plan {id}"),
    }
}

/// Drops a plan that was shown but not run.
#[tauri::command]
pub fn te_discard(id: u32, plans: State<'_, TePlans>) {
    if let Ok(mut open) = plans.0.lock() {
        open.remove(&id);
    }
}

/// Runs step `index` of plan `id` in a terminal.
#[tauri::command]
pub async fn te_step_start(
    id: u32,
    index: usize,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
    plans: State<'_, TePlans>,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<SessionInfo, CommandError> {
    let (step, prepare) = plans
        .0
        .lock()
        .ok()
        .and_then(|open| {
            open.get(&id).and_then(|p| {
                let prepare = (index == 0).then(|| p.prepare.clone()).flatten();
                p.steps.get(index).cloned().map(|step| (step, prepare))
            })
        })
        .ok_or_else(|| unknown_plan(id))?;
    if let Some(folder) = prepare {
        aiw_core::accounts::create_private(&folder).map_err(|e| CommandError {
            code: "te.account_folder".into(),
            detail: format!("{}: {e}", folder.display()),
        })?;
    }
    if let Some(parent) = step.cwd.parent().filter(|_| !step.cwd.exists()) {
        std::fs::create_dir_all(parent).ok();
    }
    std::fs::create_dir_all(&step.cwd).ok();
    let spec = LaunchSpec {
        program: step.program,
        args: step.args,
        cwd: step.cwd,
        env: step.env,
    };
    terminals
        .inner()
        .start(&spec, cols, rows, events)
        .map_err(|detail| CommandError {
            code: "terminal.start".into(),
            detail,
        })
}

#[derive(Deserialize)]
pub struct StepFailure {
    pub step: usize,
    pub code: Option<u32>,
}

/// After the last step (or the one that failed): reads the state again and
/// says what changed.
#[tauri::command]
pub async fn te_finish(
    id: u32,
    failed: Option<StepFailure>,
    plans: State<'_, TePlans>,
) -> Result<TeOutcome, CommandError> {
    let plan = plans
        .0
        .lock()
        .ok()
        .and_then(|mut open| open.remove(&id))
        .ok_or_else(|| unknown_plan(id))?;
    tauri::async_runtime::spawn_blocking(move || {
        let clone = clone_path()?;
        let after = seen(
            plan.agent,
            &plan.program,
            &plan.env,
            &clone,
            plan.project.as_deref(),
        );
        Ok(te::outcome(
            plan.action,
            failed.map(|f| (f.step, f.code)),
            &plan.before,
            &after,
        ))
    })
    .await?
}
