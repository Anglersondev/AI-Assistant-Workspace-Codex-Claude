//! Microsoft TokenEconomizer: the official plugin, managed per agent and per
//! account (D-23).
//!
//! The app keeps one clone of the official repository in its data folder and
//! installs the plugin from it with each agent's own `plugin` commands. What
//! the app says about the plugin comes from those commands' JSON
//! (`claude plugin list --json`, `codex plugin list --json`) and from the
//! plugin's own `te` command (`te doctor`, `te status --json`,
//! `te config show`), never from searching files for a word.
//!
//! Nothing here touches `TOKEN_OPTIMIZER_*` variables, which belong to an
//! unrelated tool.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::agents::Agent;
use crate::process::{self, Invocation};

pub const REPO_URL: &str = "https://github.com/microsoft/TokenEconomizer.git";
pub const MARKETPLACE: &str = "tokeneconomizer";
pub const PLUGIN_ID: &str = "tokeneconomizer@tokeneconomizer";
pub const MIN_PYTHON: (u32, u32) = (3, 10);

const READ_TIMEOUT: Duration = Duration::from_secs(30);

// ---------------------------------------------------------------------------
// Python

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Python {
    pub path: PathBuf,
    /// As `--version` printed it, for example `3.13.18`.
    pub version: String,
    /// At least [`MIN_PYTHON`].
    pub ok: bool,
}

/// `Python 3.13.18` → (3, 13, 18).
pub fn parse_python_version(text: &str) -> Option<(u32, u32, u32)> {
    let rest = text.trim().strip_prefix("Python ")?;
    let mut parts = rest
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty());
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    Some((major, minor, patch))
}

/// The names the plugin's own `te` launcher tries, in its order (macOS and
/// Linux). On Windows it tries `python3`, `python` and `py -3`.
const PYTHON_NAMES: [&str; 8] = [
    "python3",
    "python3.15",
    "python3.14",
    "python3.13",
    "python3.12",
    "python3.11",
    "python3.10",
    "python",
];

/// The Python the plugin will use: the first one new enough, else the first
/// one found (reported as too old), like the `te` launcher.
pub fn find_python() -> Option<Python> {
    let mut first_old: Option<Python> = None;
    let names: &[&str] = if cfg!(windows) {
        &["python3", "python", "py"]
    } else {
        &PYTHON_NAMES
    };
    for name in names {
        let Some(path) = process::find_program(name) else {
            continue;
        };
        let call = Invocation::new(&path);
        let call = if name == &"py" { call.arg("-3") } else { call };
        let call = call
            .arg("--version")
            .env("PYTHON_MANAGER_AUTOMATIC_INSTALL", "false")
            .timeout(Duration::from_secs(8));
        let Ok(out) = process::run(&call) else {
            continue;
        };
        if !out.success() {
            continue;
        }
        let text = if out.stdout.trim().is_empty() {
            &out.stderr
        } else {
            &out.stdout
        };
        let Some((major, minor, patch)) = parse_python_version(text) else {
            continue;
        };
        let python = Python {
            path,
            version: format!("{major}.{minor}.{patch}"),
            ok: (major, minor) >= MIN_PYTHON,
        };
        if python.ok {
            return Some(python);
        }
        first_old.get_or_insert(python);
    }
    first_old
}

// ---------------------------------------------------------------------------
// The clone

pub fn clone_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("integrations").join("TokenEconomizer")
}

/// The folder each agent installs the plugin from.
pub fn plugin_dir(clone: &Path) -> PathBuf {
    clone.join("plugin")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum CloneState {
    Missing,
    /// A Git checkout of the official repository.
    Official {
        commit: String,
    },
    /// A folder that is not a checkout of the official repository. The app
    /// does not install from it.
    Other {
        detail: String,
    },
}

/// `https://github.com/microsoft/TokenEconomizer.git`, `git@github.com:…`
/// and case or trailing-slash variants all name the official repository.
pub fn is_official_remote(url: &str) -> bool {
    let url = url.trim().trim_end_matches('/');
    let url = url.strip_suffix(".git").unwrap_or(url).to_ascii_lowercase();
    url == "https://github.com/microsoft/tokeneconomizer"
        || url == "git@github.com:microsoft/tokeneconomizer"
        || url == "ssh://git@github.com/microsoft/tokeneconomizer"
}

pub fn read_clone(git: &Path, clone: &Path) -> CloneState {
    if !clone.exists() {
        return CloneState::Missing;
    }
    let git_out = |args: &[&str]| {
        let call = Invocation::new(git)
            .arg("-C")
            .arg(clone)
            .args(args.iter().copied())
            .timeout(READ_TIMEOUT);
        match process::run(&call) {
            Ok(out) if out.success() => Ok(out.stdout.trim().to_string()),
            Ok(out) => Err(out.stderr.trim().to_string()),
            Err(error) => Err(error.to_string()),
        }
    };
    let remote = match git_out(&["remote", "get-url", "origin"]) {
        Ok(remote) => remote,
        Err(detail) => return CloneState::Other { detail },
    };
    if !is_official_remote(&remote) {
        return CloneState::Other {
            detail: format!("origin is {remote}"),
        };
    }
    match git_out(&["rev-parse", "HEAD"]) {
        Ok(commit) if commit.len() >= 7 => CloneState::Official { commit },
        Ok(other) => CloneState::Other { detail: other },
        Err(detail) => CloneState::Other { detail },
    }
}

/// The newest commit of the official repository's default branch, from
/// `git ls-remote <url> HEAD`. Runs only when the person asks.
pub fn parse_ls_remote_head(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let commit = parts.next()?;
        (parts.next() == Some("HEAD")
            && commit.len() == 40
            && commit.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| commit.to_string())
    })
}

// ---------------------------------------------------------------------------
// The plugin in each agent

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PluginState {
    NotInstalled,
    Installed {
        enabled: bool,
        version: Option<String>,
        /// Installed from the app's clone, so updating the clone updates it.
        from_app_clone: bool,
        source: Option<String>,
    },
    /// The agent's list could not be read; the detail is shown as is.
    Unknown {
        detail: String,
    },
}

fn same_folder(a: &str, b: &Path) -> bool {
    let a = Path::new(a);
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// `claude plugin list --json`: an array of installed plugins.
pub fn parse_claude_plugins(json: &str, clone: &Path) -> Result<PluginState, String> {
    let list: Vec<Value> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let Some(entry) = list.iter().find(|p| p["id"] == PLUGIN_ID) else {
        return Ok(PluginState::NotInstalled);
    };
    let source = entry["readFromFolder"].as_str().map(str::to_string);
    Ok(PluginState::Installed {
        enabled: entry["enabled"].as_bool().unwrap_or(false),
        version: entry["version"].as_str().map(str::to_string),
        from_app_clone: source
            .as_deref()
            .is_some_and(|s| same_folder(s, &plugin_dir(clone))),
        source,
    })
}

/// `codex plugin list --json`: `{"installed": […], "available": […]}`.
pub fn parse_codex_plugins(json: &str, clone: &Path) -> Result<PluginState, String> {
    let data: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let installed = data["installed"]
        .as_array()
        .ok_or("no \"installed\" list")?;
    let Some(entry) = installed
        .iter()
        .find(|p| p["pluginId"] == PLUGIN_ID && p["installed"].as_bool() != Some(false))
    else {
        return Ok(PluginState::NotInstalled);
    };
    let source = entry["source"]["path"].as_str().map(str::to_string);
    Ok(PluginState::Installed {
        enabled: entry["enabled"].as_bool().unwrap_or(false),
        version: entry["version"].as_str().map(str::to_string),
        from_app_clone: source
            .as_deref()
            .is_some_and(|s| same_folder(s, &plugin_dir(clone))),
        source,
    })
}

/// Reads the plugin's state with the agent's own list, in the account's
/// folder (`env`).
/// The account folder these variables point the agent at, if any.
pub fn account_folder(env: &[(String, String)]) -> Option<&Path> {
    env.iter()
        .find(|(name, _)| name == "CLAUDE_CONFIG_DIR" || name == "CODEX_HOME")
        .map(|(_, value)| Path::new(value.as_str()))
}

pub fn plugin_state(
    agent: Agent,
    program: &Path,
    env: &[(String, String)],
    clone: &Path,
) -> PluginState {
    // A folder that does not exist holds no plugin. Codex refuses to start
    // with `CODEX_HOME` pointing at one, so the list is not asked.
    if account_folder(env).is_some_and(|dir| !dir.is_dir()) {
        return PluginState::NotInstalled;
    }
    let mut call = Invocation::new(program)
        .args(["plugin", "list", "--json"])
        .timeout(READ_TIMEOUT);
    for (name, value) in env {
        call = call.env(name, value);
    }
    let out = match process::run(&call) {
        Ok(out) if out.success() => out,
        Ok(out) => {
            return PluginState::Unknown {
                detail: first_line(&out.stderr)
                    .or_else(|| first_line(&out.stdout))
                    .unwrap_or_else(|| format!("exit code {:?}", out.code)),
            };
        }
        Err(error) => {
            return PluginState::Unknown {
                detail: error.to_string(),
            };
        }
    };
    let parsed = match agent {
        Agent::Claude => parse_claude_plugins(&out.stdout, clone),
        Agent::Codex => parse_codex_plugins(&out.stdout, clone),
    };
    parsed.unwrap_or_else(|detail| PluginState::Unknown { detail })
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(200).collect())
}

// ---------------------------------------------------------------------------
// Versions the plugin was tested with

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestedRange {
    pub low: String,
    pub high: String,
}

/// Reads the "Supported versions" table of the clone's README, so the range
/// follows the repository instead of a copy in the app.
pub fn tested_range(readme: &str, agent: Agent) -> Option<TestedRange> {
    let name = match agent {
        Agent::Claude => "Claude Code",
        Agent::Codex => "Codex",
    };
    readme.lines().find_map(|line| {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() < 3 || cells[1] != name {
            return None;
        }
        let (low, high) = cells[2].split_once(" to ")?;
        let clean = |v: &str| {
            v.split_whitespace()
                .next()
                .filter(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
                .map(str::to_string)
        };
        Some(TestedRange {
            low: clean(low)?,
            high: clean(high)?,
        })
    })
}

fn numbers(version: &str) -> Vec<u64> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect()
}

/// The first `x.y.z` in a `--version` line such as `2.1.346 (Claude Code)`
/// or `codex-cli 0.177.4`.
pub fn version_in(text: &str) -> Option<String> {
    text.split_whitespace()
        .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()) && w.contains('.'))
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_digit()).to_string())
}

/// Whether `version` falls inside the tested range.
pub fn within(version: &str, range: &TestedRange) -> bool {
    let v = numbers(version);
    v >= numbers(&range.low) && v <= numbers(&range.high)
}

// ---------------------------------------------------------------------------
// The plugin's own `te` command

/// `<clone>/plugin/scripts/te` (`te.cmd` on Windows).
pub fn te_program(clone: &Path) -> PathBuf {
    let name = if cfg!(windows) { "te.cmd" } else { "te" };
    plugin_dir(clone).join("scripts").join(name)
}

/// A `te` call: `te [--host AGENT] [--cwd FOLDER] ARGS…`, with the account's
/// folder in the environment.
pub fn te_call(
    clone: &Path,
    host: Option<Agent>,
    cwd: Option<&Path>,
    args: &[&str],
    env: &[(String, String)],
) -> Invocation {
    let mut call = Invocation::new(te_program(clone)).timeout(Duration::from_secs(60));
    if let Some(agent) = host {
        call = call.arg("--host").arg(agent.program_name());
    }
    if let Some(folder) = cwd {
        call = call.arg("--cwd").arg(folder).cwd(folder);
    }
    call = call.args(args.iter().copied());
    for (name, value) in env {
        call = call.env(name, value);
    }
    call
}

fn run_te(call: &Invocation) -> Result<String, String> {
    match process::run(call) {
        Ok(out) if out.success() => Ok(out.stdout),
        Ok(out) => Err(first_line(&out.stderr)
            .or_else(|| first_line(&out.stdout))
            .unwrap_or_else(|| format!("exit code {:?}", out.code))),
        Err(error) => Err(error.to_string()),
    }
}

/// `te doctor`: one `name  value` line per check.
pub fn parse_doctor(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_end();
            let split = line.find("  ")?;
            let (name, value) = line.split_at(split);
            let name = name.trim();
            let value = value.trim();
            (!name.is_empty() && !value.is_empty()).then(|| (name.to_string(), value.to_string()))
        })
        .collect()
}

pub fn doctor(
    clone: &Path,
    cwd: &Path,
    env: &[(String, String)],
) -> Result<Vec<(String, String)>, String> {
    run_te(&te_call(clone, None, Some(cwd), &["doctor"], env)).map(|text| parse_doctor(&text))
}

/// Whether `te doctor` says the Claude tool catalog was recorded.
pub fn catalog_present(doctor: &[(String, String)]) -> Option<bool> {
    doctor
        .iter()
        .find(|(name, _)| name == "claude")
        .map(|(_, value)| value.contains("catalog present"))
}

// ---------------------------------------------------------------------------
// Status of one repository

/// The plugin's session ledger (`plugin/accounting.py`). It records what
/// sessions cost and what the plugin itself spent, in effective tokens. It is
/// not a measure of savings.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Ledger {
    pub sessions: u64,
    pub imported_sessions: u64,
    pub priced_sessions: u64,
    /// Sessions priced on the plugin's fallback curve: the total is approximate.
    pub fallback_sessions: u64,
    pub effective_tokens: u64,
    pub overhead_tokens: u64,
    pub overhead_frac: f64,
    pub requests: u64,
    pub nudges: u64,
    pub aborts: u64,
    pub turns: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RepoStatus {
    pub repo: String,
    pub repo_root: String,
    pub microskills: String,
    pub facts_injected: u64,
    pub sessions_folded: u64,
    pub toolprune: String,
    pub proposal: Vec<String>,
    pub applied: Vec<String>,
    pub loopguard: String,
    pub ledger: Ledger,
    pub warnings: Vec<String>,
}

fn as_u64(v: &Value) -> u64 {
    v.as_u64()
        .or_else(|| v.as_f64().map(|f| f.max(0.0) as u64))
        .unwrap_or(0)
}

fn names(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| match item {
                    Value::String(s) => s.clone(),
                    Value::Object(o) => ["tool", "name", "item", "id"]
                        .iter()
                        .find_map(|k| o.get(*k).and_then(Value::as_str))
                        .map(str::to_string)
                        .unwrap_or_else(|| item.to_string()),
                    other => other.to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `te --host AGENT status --json`.
pub fn parse_status(json: &str) -> Result<RepoStatus, String> {
    let d: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if !d.is_object() || d.get("repo").is_none() {
        return Err("not a TokenEconomizer status".into());
    }
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let ledger = &d["ledger"];
    Ok(RepoStatus {
        repo: text(&d["repo"]),
        repo_root: text(&d["repo_root"]),
        microskills: text(&d["microskills"]["profile"]),
        facts_injected: as_u64(&d["microskills"]["injected_lines"]),
        sessions_folded: as_u64(&d["microskills"]["sessions_folded"]),
        toolprune: text(&d["toolprune"]["mode"]),
        proposal: names(&d["toolprune"]["proposal"]),
        applied: names(&d["toolprune"]["applied"]),
        loopguard: text(&d["loopguard"]["mode"]),
        ledger: Ledger {
            sessions: as_u64(&ledger["sessions"]),
            imported_sessions: as_u64(&ledger["imported_sessions"]),
            priced_sessions: as_u64(&ledger["priced_sessions"]),
            fallback_sessions: as_u64(&ledger["fallback_sessions"]),
            effective_tokens: as_u64(&ledger["effective_tokens"]),
            overhead_tokens: as_u64(&ledger["overhead_tokens"]),
            overhead_frac: ledger["overhead_frac"].as_f64().unwrap_or(0.0),
            requests: as_u64(&ledger["requests"]),
            nudges: as_u64(&ledger["nudges"]),
            aborts: as_u64(&ledger["aborts"]),
            turns: as_u64(&ledger["turns"]),
        },
        warnings: d["warnings"]
            .as_array()
            .map(|w| {
                w.iter()
                    .map(|x| {
                        x.as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| x.to_string())
                    })
                    .collect()
            })
            .unwrap_or_default(),
    })
}

pub fn status(
    clone: &Path,
    agent: Agent,
    project: &Path,
    env: &[(String, String)],
) -> Result<RepoStatus, String> {
    run_te(&te_call(
        clone,
        Some(agent),
        Some(project),
        &["status", "--json"],
        env,
    ))
    .and_then(|json| parse_status(&json))
}

/// `te microskills`: the facts injected here, as the plugin words them.
pub fn microskills_text(
    clone: &Path,
    agent: Agent,
    project: &Path,
    env: &[(String, String)],
) -> Result<String, String> {
    run_te(&te_call(
        clone,
        Some(agent),
        Some(project),
        &["microskills"],
        env,
    ))
}

// ---------------------------------------------------------------------------
// Mechanisms and cost profiles

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mechanism {
    Microskills,
    Toolprune,
    Loopguard,
}

impl Mechanism {
    pub const ALL: [Mechanism; 3] = [
        Mechanism::Microskills,
        Mechanism::Toolprune,
        Mechanism::Loopguard,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Mechanism::Microskills => "microskills",
            Mechanism::Toolprune => "toolprune",
            Mechanism::Loopguard => "loopguard",
        }
    }

    /// The values `te config set` accepts (from its own error message and
    /// the plugin README's settings table).
    pub fn values(self) -> &'static [&'static str] {
        match self {
            Mechanism::Microskills => &["off", "envfacts", "distiller", "envfacts+distiller"],
            Mechanism::Toolprune => &["auto", "propose", "off"],
            Mechanism::Loopguard => &["nudge", "off"],
        }
    }

    /// Whether this value makes calls to a model through the agent's CLI.
    pub fn calls_model(self, value: &str) -> bool {
        match self {
            Mechanism::Microskills => value.contains("distiller"),
            Mechanism::Toolprune => false,
            Mechanism::Loopguard => value == "nudge",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mechanisms {
    pub microskills: String,
    pub toolprune: String,
    pub loopguard: String,
}

impl Mechanisms {
    pub fn get(&self, mechanism: Mechanism) -> &str {
        match mechanism {
            Mechanism::Microskills => &self.microskills,
            Mechanism::Toolprune => &self.toolprune,
            Mechanism::Loopguard => &self.loopguard,
        }
    }
}

/// `te config show`: the effective value of each mechanism here.
pub fn parse_config(json: &str) -> Result<Mechanisms, String> {
    let d: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let read = |section: &str| {
        d[section][section]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| format!("no {section} value"))
    };
    Ok(Mechanisms {
        microskills: read("microskills")?,
        toolprune: read("toolprune")?,
        loopguard: read("loopguard")?,
    })
}

pub fn config(
    clone: &Path,
    project: &Path,
    env: &[(String, String)],
) -> Result<Mechanisms, String> {
    run_te(&te_call(
        clone,
        None,
        Some(project),
        &["config", "show"],
        env,
    ))
    .and_then(|j| parse_config(&j))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Economy,
    Balanced,
    Full,
}

impl Profile {
    pub const ALL: [Profile; 3] = [Profile::Economy, Profile::Balanced, Profile::Full];

    /// The official keys each profile writes (`integracoes.md`, section 6).
    pub fn mechanisms(self) -> Mechanisms {
        let (m, t, l) = match self {
            Profile::Economy => ("envfacts", "propose", "off"),
            Profile::Balanced => ("envfacts", "auto", "nudge"),
            Profile::Full => ("envfacts+distiller", "auto", "nudge"),
        };
        Mechanisms {
            microskills: m.into(),
            toolprune: t.into(),
            loopguard: l.into(),
        }
    }

    /// The profile these values match, if any.
    pub fn of(mechanisms: &Mechanisms) -> Option<Profile> {
        Profile::ALL
            .into_iter()
            .find(|p| &p.mechanisms() == mechanisms)
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("{key}={value} is not a value TokenEconomizer accepts")]
    BadValue { key: String, value: String },
    #[error("nothing to change")]
    Empty,
}

/// `te config set KEY=VALUE … [--global]`, only with known keys and values.
pub fn config_set_args(
    values: &[(Mechanism, String)],
    global: bool,
) -> Result<Vec<String>, ConfigError> {
    if values.is_empty() {
        return Err(ConfigError::Empty);
    }
    let mut args = vec!["config".to_string(), "set".to_string()];
    for (mechanism, value) in values {
        if !mechanism.values().contains(&value.as_str()) {
            return Err(ConfigError::BadValue {
                key: mechanism.key().into(),
                value: value.clone(),
            });
        }
        args.push(format!("{}={value}", mechanism.key()));
    }
    if global {
        args.push("--global".into());
    }
    Ok(args)
}

/// Sets the values and reads them back; the result is what `config show`
/// says afterwards, not the command's message.
pub fn apply_config(
    clone: &Path,
    project: &Path,
    values: &[(Mechanism, String)],
    global: bool,
    env: &[(String, String)],
) -> Result<Mechanisms, String> {
    let args = config_set_args(values, global).map_err(|e| e.to_string())?;
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_te(&te_call(clone, None, Some(project), &refs, env))?;
    config(clone, project, env)
}

// ---------------------------------------------------------------------------
// Install, update, remove: steps run in the app's terminal

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeAction {
    Install,
    Update,
    Uninstall,
    /// `te --host claude toolprune refresh-catalog` (Claude Code only).
    RefreshCatalog,
    /// `te toolprune restore` in one project.
    Restore,
    /// `toolprune apply`: write a waiting proposal (with `toolprune=propose`).
    ApplyProposal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<(String, String)>,
}

impl Step {
    fn new(program: &Path, args: Vec<String>, cwd: &Path, env: &[(String, String)]) -> Self {
        Step {
            program: program.to_path_buf(),
            args,
            cwd: cwd.to_path_buf(),
            env: env.to_vec(),
        }
    }

    /// The command as the person would type it, for display only.
    pub fn display(&self) -> String {
        let mut text = String::new();
        for (name, value) in &self.env {
            text.push_str(&format!(
                "{name}={} ",
                crate::external_terminal::sh_quote(value)
            ));
        }
        let program = self.program.file_name().map_or_else(
            || self.program.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        text.push_str(&program);
        for arg in &self.args {
            text.push(' ');
            if arg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./@=:+".contains(c))
            {
                text.push_str(arg);
            } else {
                text.push_str(&crate::external_terminal::sh_quote(arg));
            }
        }
        text
    }
}

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|a| a.to_string()).collect()
}

fn path_arg(path: &Path) -> String {
    let text = path.to_string_lossy().into_owned();
    // The README asks for forward slashes on Windows (`C:/…`).
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}

/// What the steps need to know about this computer.
pub struct Context<'a> {
    pub agent: Agent,
    pub agent_program: &'a Path,
    pub git: Option<&'a Path>,
    pub clone: &'a Path,
    pub cloned: bool,
    /// Folder the agent commands run in (the person's home).
    pub home: &'a Path,
    pub env: &'a [(String, String)],
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PlanError {
    #[error("git was not found")]
    NoGit,
    #[error("the TokenEconomizer folder is not a clone of the official repository")]
    NotOfficial,
    #[error("TokenEconomizer is not cloned yet")]
    NotCloned,
    #[error("this action is only for Claude Code")]
    ClaudeOnly,
    #[error("no project folder")]
    NoProject,
}

impl PlanError {
    pub fn code(&self) -> &'static str {
        match self {
            PlanError::NoGit => "te.no_git",
            PlanError::NotOfficial => "te.not_official",
            PlanError::NotCloned => "te.not_cloned",
            PlanError::ClaudeOnly => "te.claude_only",
            PlanError::NoProject => "te.no_project",
        }
    }
}

fn marketplace_add(ctx: &Context) -> Step {
    Step::new(
        ctx.agent_program,
        vec![
            "plugin".into(),
            "marketplace".into(),
            "add".into(),
            path_arg(ctx.clone),
        ],
        ctx.home,
        ctx.env,
    )
}

fn plugin_install(ctx: &Context) -> Step {
    let verb = match ctx.agent {
        Agent::Claude => "install",
        Agent::Codex => "add",
    };
    Step::new(
        ctx.agent_program,
        s(&["plugin", verb, PLUGIN_ID]),
        ctx.home,
        ctx.env,
    )
}

/// The official install: clone once, then the agent's marketplace and
/// plugin commands (README, "Install").
pub fn install_steps(ctx: &Context, clone_state: &CloneState) -> Result<Vec<Step>, PlanError> {
    let mut steps = Vec::new();
    match clone_state {
        CloneState::Missing => {
            let git = ctx.git.ok_or(PlanError::NoGit)?;
            let parent = ctx.clone.parent().unwrap_or(ctx.home);
            steps.push(Step::new(
                git,
                vec!["clone".into(), REPO_URL.into(), path_arg(ctx.clone)],
                parent,
                &[],
            ));
        }
        CloneState::Official { .. } => {}
        CloneState::Other { .. } => return Err(PlanError::NotOfficial),
    }
    steps.push(marketplace_add(ctx));
    steps.push(plugin_install(ctx));
    Ok(steps)
}

/// The official update: `git pull` in the clone (fast-forward only), then
/// for Codex the `plugin add` line again (README, "To update").
pub fn update_steps(ctx: &Context, clone_state: &CloneState) -> Result<Vec<Step>, PlanError> {
    match clone_state {
        CloneState::Official { .. } => {}
        CloneState::Missing => return Err(PlanError::NotCloned),
        CloneState::Other { .. } => return Err(PlanError::NotOfficial),
    }
    let git = ctx.git.ok_or(PlanError::NoGit)?;
    let mut steps = vec![Step::new(
        git,
        vec![
            "-C".into(),
            path_arg(ctx.clone),
            "pull".into(),
            "--ff-only".into(),
        ],
        ctx.home,
        &[],
    )];
    if ctx.agent == Agent::Codex {
        steps.push(plugin_install(ctx));
    }
    Ok(steps)
}

/// The official removal (plugin README, "Uninstall"): give back the tools
/// the plugin left out in each project, then the agent's own uninstall and
/// marketplace removal. `~/.tokeneconomizer` is kept.
pub fn uninstall_steps(ctx: &Context, restore_in: &[PathBuf]) -> Vec<Step> {
    let mut steps: Vec<Step> = restore_in
        .iter()
        .filter(|folder| folder.is_dir())
        .map(|folder| {
            Step::new(
                &te_program(ctx.clone),
                vec![
                    "--host".into(),
                    ctx.agent.program_name().into(),
                    "--cwd".into(),
                    folder.to_string_lossy().into_owned(),
                    "toolprune".into(),
                    "restore".into(),
                ],
                folder,
                ctx.env,
            )
        })
        .collect();
    let remove = match ctx.agent {
        Agent::Claude => "uninstall",
        Agent::Codex => "remove",
    };
    steps.push(Step::new(
        ctx.agent_program,
        s(&["plugin", remove, PLUGIN_ID]),
        ctx.home,
        ctx.env,
    ));
    steps.push(Step::new(
        ctx.agent_program,
        s(&["plugin", "marketplace", "remove", MARKETPLACE]),
        ctx.home,
        ctx.env,
    ));
    steps
}

pub fn refresh_catalog_steps(ctx: &Context) -> Result<Vec<Step>, PlanError> {
    if ctx.agent != Agent::Claude {
        return Err(PlanError::ClaudeOnly);
    }
    if !ctx.cloned {
        return Err(PlanError::NotCloned);
    }
    Ok(vec![Step::new(
        &te_program(ctx.clone),
        s(&["--host", "claude", "toolprune", "refresh-catalog"]),
        ctx.home,
        ctx.env,
    )])
}

pub fn restore_steps(ctx: &Context, project: Option<&Path>) -> Result<Vec<Step>, PlanError> {
    toolprune_steps(ctx, project, "restore")
}

pub fn apply_proposal_steps(ctx: &Context, project: Option<&Path>) -> Result<Vec<Step>, PlanError> {
    toolprune_steps(ctx, project, "apply")
}

fn toolprune_steps(
    ctx: &Context,
    project: Option<&Path>,
    verb: &str,
) -> Result<Vec<Step>, PlanError> {
    let project = project.ok_or(PlanError::NoProject)?;
    if !ctx.cloned {
        return Err(PlanError::NotCloned);
    }
    Ok(vec![Step::new(
        &te_program(ctx.clone),
        vec![
            "--host".into(),
            ctx.agent.program_name().into(),
            "--cwd".into(),
            project.to_string_lossy().into_owned(),
            "toolprune".into(),
            verb.into(),
        ],
        project,
        ctx.env,
    )])
}

/// Folders where `te repos --json` says the plugin left tools out for
/// `agent`, so removal can give them back first.
pub fn pruned_folders(repos_json: &str, agent: Agent) -> Vec<PathBuf> {
    let Ok(d) = serde_json::from_str::<Value>(repos_json) else {
        return Vec::new();
    };
    let mut folders = Vec::new();
    for repo in d["repos"].as_array().into_iter().flatten() {
        let Some(by_path) = repo["pruned"][agent.program_name()].as_object() else {
            continue;
        };
        for (path, count) in by_path {
            if as_u64(count) == 0 {
                continue;
            }
            if !path.is_empty() {
                folders.push(PathBuf::from(path));
            } else {
                folders.extend(
                    repo["checkouts"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(PathBuf::from),
                );
            }
        }
    }
    folders.sort();
    folders.dedup();
    folders
}

pub fn repos_json(clone: &Path, env: &[(String, String)]) -> Result<String, String> {
    run_te(&te_call(clone, None, None, &["repos", "--json"], env))
}

// ---------------------------------------------------------------------------
// Outcome, decided by reading the state again

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Seen {
    pub plugin: PluginState,
    pub commit: Option<String>,
    pub catalog: Option<bool>,
    pub applied: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TeOutcome {
    Installed {
        version: Option<String>,
        enabled: bool,
    },
    NotInstalledYet,
    Updated {
        from: String,
        to: String,
    },
    Unchanged {
        commit: String,
    },
    Removed,
    StillInstalled,
    CatalogRecorded,
    Restored,
    /// `te status` lists more pruned tools than before.
    ProposalApplied {
        applied: usize,
    },
    /// A step failed; the ones after it did not run.
    Failed {
        step: usize,
        code: Option<u32>,
    },
    /// The state did not confirm the action.
    NotConfirmed,
}

/// `failed`: the step that exited with an error, if any. Exit codes alone
/// never decide success.
pub fn outcome(
    action: TeAction,
    failed: Option<(usize, Option<u32>)>,
    before: &Seen,
    after: &Seen,
) -> TeOutcome {
    let installed = matches!(after.plugin, PluginState::Installed { .. });
    match action {
        TeAction::Install => match &after.plugin {
            PluginState::Installed {
                version, enabled, ..
            } => TeOutcome::Installed {
                version: version.clone(),
                enabled: *enabled,
            },
            _ => match failed {
                Some((step, code)) => TeOutcome::Failed { step, code },
                None => TeOutcome::NotInstalledYet,
            },
        },
        TeAction::Update => match (&before.commit, &after.commit, failed) {
            (_, _, Some((step, code))) => TeOutcome::Failed { step, code },
            (Some(from), Some(to), None) if from != to => TeOutcome::Updated {
                from: from.clone(),
                to: to.clone(),
            },
            (_, Some(to), None) => TeOutcome::Unchanged { commit: to.clone() },
            _ => TeOutcome::NotConfirmed,
        },
        TeAction::Uninstall => {
            if !installed && !matches!(after.plugin, PluginState::Unknown { .. }) {
                TeOutcome::Removed
            } else if let Some((step, code)) = failed {
                TeOutcome::Failed { step, code }
            } else {
                TeOutcome::StillInstalled
            }
        }
        TeAction::RefreshCatalog => match (after.catalog, failed) {
            (Some(true), None) => TeOutcome::CatalogRecorded,
            (_, Some((step, code))) => TeOutcome::Failed { step, code },
            _ => TeOutcome::NotConfirmed,
        },
        TeAction::Restore => match (after.applied, failed) {
            (Some(0), None) => TeOutcome::Restored,
            (_, Some((step, code))) => TeOutcome::Failed { step, code },
            _ => TeOutcome::NotConfirmed,
        },
        TeAction::ApplyProposal => match (before.applied, after.applied, failed) {
            (_, _, Some((step, code))) => TeOutcome::Failed { step, code },
            (Some(was), Some(now), None) if now > was => {
                TeOutcome::ProposalApplied { applied: now }
            }
            _ => TeOutcome::NotConfirmed,
        },
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    #[test]
    fn python_versions() {
        assert_eq!(parse_python_version("Python 3.13.18\n"), Some((3, 13, 18)));
        assert_eq!(parse_python_version("Python 3.10.0rc1"), Some((3, 10, 0)));
        assert_eq!(parse_python_version("Python 3.9"), Some((3, 9, 0)));
        assert_eq!(parse_python_version("python3"), None);
        assert!((3, 10) >= MIN_PYTHON && (3, 9) < MIN_PYTHON);
    }

    #[test]
    fn only_the_official_repository_counts() {
        assert!(is_official_remote(
            "https://github.com/microsoft/TokenEconomizer.git"
        ));
        assert!(is_official_remote(
            "https://github.com/microsoft/tokeneconomizer/"
        ));
        assert!(is_official_remote(
            "git@github.com:microsoft/TokenEconomizer.git"
        ));
        assert!(!is_official_remote(
            "https://github.com/someone/TokenEconomizer.git"
        ));
        assert!(!is_official_remote(
            "https://github.com/microsoft/TokenEconomizer-fork"
        ));
    }

    #[test]
    fn ls_remote_head() {
        let text = "7993da53b42288263e2837c96707a2fc30f90066\tHEAD\n";
        assert_eq!(
            parse_ls_remote_head(text).as_deref(),
            Some("7993da53b42288263e2837c96707a2fc30f90066")
        );
        assert_eq!(parse_ls_remote_head("abc\tHEAD"), None);
        assert_eq!(parse_ls_remote_head(""), None);
    }

    #[test]
    fn tested_ranges_come_from_the_readme_table() {
        let readme = "| Agent | Supported | Older versions |\n|---|---|---|\n| Claude Code | 2.1.300 to 2.1.329 | not supported |\n| Codex | 0.153.1 to 0.171.0 | not supported |\n| Copilot CLI | 1.0.83 to 1.0.114 | not supported |\n";
        let claude = tested_range(readme, Agent::Claude).unwrap();
        assert_eq!(
            (claude.low.as_str(), claude.high.as_str()),
            ("2.1.300", "2.1.329")
        );
        let codex = tested_range(readme, Agent::Codex).unwrap();
        assert_eq!(codex.high, "0.171.0");
        assert!(within("2.1.310", &claude));
        assert!(!within("2.1.346", &claude));
        assert!(!within("0.177.4", &codex));
        assert!(within("0.171.0", &codex));
        assert_eq!(
            version_in("2.1.346 (Claude Code)").as_deref(),
            Some("2.1.346")
        );
        assert_eq!(version_in("codex-cli 0.177.4").as_deref(), Some("0.177.4"));
    }

    #[test]
    fn doctor_lines() {
        let rows = parse_doctor(
            "python      3.13.18 ok\nstate root  /HOME/.tokeneconomizer (writable)\nclaude      catalog not probed\n",
        );
        assert_eq!(rows[0], ("python".into(), "3.13.18 ok".into()));
        assert_eq!(rows[1].0, "state root");
        assert_eq!(catalog_present(&rows), Some(false));
        let after = parse_doctor("claude      catalog present\n");
        assert_eq!(catalog_present(&after), Some(true));
        assert_eq!(catalog_present(&[]), None);
    }

    #[test]
    fn values_outside_the_official_lists_are_refused() {
        assert_eq!(
            config_set_args(&[(Mechanism::Loopguard, "off".into())], true).unwrap(),
            ["config", "set", "loopguard=off", "--global"]
        );
        assert!(
            config_set_args(&[(Mechanism::Microskills, "on; rm -rf /".into())], false).is_err()
        );
        assert_eq!(config_set_args(&[], false), Err(ConfigError::Empty));
    }

    #[test]
    fn profiles() {
        for profile in Profile::ALL {
            assert_eq!(Profile::of(&profile.mechanisms()), Some(profile));
            for m in Mechanism::ALL {
                assert!(m.values().contains(&profile.mechanisms().get(m)));
            }
        }
        let economy = Profile::Economy.mechanisms();
        assert!(
            Mechanism::ALL
                .iter()
                .all(|m| !m.calls_model(economy.get(*m)))
        );
        assert!(
            Mechanism::Loopguard
                .calls_model(Profile::Balanced.mechanisms().get(Mechanism::Loopguard))
        );
        assert!(
            Mechanism::Microskills
                .calls_model(Profile::Full.mechanisms().get(Mechanism::Microskills))
        );
        let custom = Mechanisms {
            microskills: "off".into(),
            toolprune: "auto".into(),
            loopguard: "nudge".into(),
        };
        assert_eq!(Profile::of(&custom), None);
    }

    #[test]
    fn te_calls_carry_only_the_account_folder() {
        let env = vec![("CLAUDE_CONFIG_DIR".to_string(), "/a".to_string())];
        let call = te_call(
            Path::new("/clone"),
            Some(Agent::Claude),
            Some(Path::new("/p")),
            &["status", "--json"],
            &env,
        );
        assert_eq!(
            call.program,
            PathBuf::from("/clone/plugin/scripts").join(if cfg!(windows) {
                "te.cmd"
            } else {
                "te"
            })
        );
        let args: Vec<_> = call
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            ["--host", "claude", "--cwd", "/p", "status", "--json"]
        );
        assert_eq!(
            call.env,
            vec![(OsString::from("CLAUDE_CONFIG_DIR"), OsString::from("/a"))]
        );
        assert!(
            call.env
                .iter()
                .all(|(n, _)| !n.to_string_lossy().starts_with("TOKEN_OPTIMIZER_"))
        );
    }
}
