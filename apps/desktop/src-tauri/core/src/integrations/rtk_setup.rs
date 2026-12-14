//! Installing, updating and removing RTK by its official methods.
//!
//! Sources, read in `rtk-ai/rtk` at the v1.3.0 release: `README.md`
//! ("Install & forget"), `INSTALL.md` and
//! `docs/guide/getting-started/installation.md` (including "Uninstall").
//!
//! Package managers run as argument lists in the app's terminal, so the person
//! sees every line and can answer their questions. The install script is
//! `curl … | sh`, which needs a shell, so the app only shows it to copy
//! (docs/decisoes.md, D-06). The app never runs `cargo install rtk` from
//! crates.io: that name belongs to another project (Rust Type Kit).

use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::integrations::rtk::{HookState, Identity, RtkStatus};
use crate::process::{self, Invocation};
use crate::tools::ProbeState;

pub const REPO_URL: &str = "https://github.com/rtk-ai/rtk";
pub const RELEASES_URL: &str = "https://github.com/rtk-ai/rtk/releases";
/// The README's command for Linux, macOS, WSL and Git Bash, shown to copy.
pub const SCRIPT_COMMAND: &str =
    "curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh | sh";
/// The winget package id, from the README.
const WINGET_ID: &str = "rtk-ai.rtk";
const LS_REMOTE_TIMEOUT: Duration = Duration::from_secs(20);

// ---------------------------------------------------------------------------
// How the installed RTK got there

/// The package managers the app can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Manager {
    Homebrew,
    Winget,
    Cargo,
}

impl Manager {
    pub fn program(self) -> &'static str {
        match self {
            Manager::Homebrew => "brew",
            Manager::Winget => "winget",
            Manager::Cargo => "cargo",
        }
    }
}

/// How the RTK on `PATH` was installed, read from where its binary lives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Method {
    /// Inside a Homebrew `Cellar/<formula>/<version>/` folder.
    Homebrew { formula: String },
    /// Inside `…\Microsoft\WinGet\`.
    Winget,
    /// In Cargo's `bin` folder (`$CARGO_HOME/bin` or `~/.cargo/bin`).
    Cargo,
    /// In the install script's folder (`$RTK_INSTALL_DIR` or `~/.local/bin`).
    Script,
    /// Anywhere else: a system package, a download or a custom build.
    Other,
}

/// Folders that identify an install method.
#[derive(Debug, Clone)]
pub struct Places {
    pub cargo_bin: Option<PathBuf>,
    pub script_dir: Option<PathBuf>,
}

impl Places {
    pub fn from_env() -> Self {
        let home = dirs::home_dir();
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        Places {
            cargo_bin: var("CARGO_HOME")
                .or_else(|| home.as_ref().map(|h| h.join(".cargo")))
                .map(|c| c.join("bin")),
            script_dir: var("RTK_INSTALL_DIR")
                .or_else(|| home.as_ref().map(|h| h.join(".local").join("bin"))),
        }
    }
}

/// Reads the install method from the binary's path and the path it resolves
/// to (Homebrew links `bin/rtk` into its `Cellar`).
pub fn detect_method(path: &Path, resolved: &Path, places: &Places) -> Method {
    for candidate in [resolved, path] {
        if let Some(formula) = homebrew_formula(candidate) {
            return Method::Homebrew { formula };
        }
    }
    let lower = |p: &Path| p.to_string_lossy().replace('\\', "/").to_lowercase();
    if [resolved, path]
        .iter()
        .any(|p| lower(p).contains("/microsoft/winget/"))
    {
        return Method::Winget;
    }
    let parent_is = |dir: &Option<PathBuf>| {
        dir.as_deref()
            .is_some_and(|dir| [resolved, path].iter().any(|p| p.parent() == Some(dir)))
    };
    if parent_is(&places.cargo_bin) {
        return Method::Cargo;
    }
    if parent_is(&places.script_dir) {
        return Method::Script;
    }
    Method::Other
}

/// `…/Cellar/<formula>/<version>/bin/rtk` → `<formula>`, when the name is a
/// plain formula name (it becomes a `brew` argument).
fn homebrew_formula(path: &Path) -> Option<String> {
    let parts: Vec<&str> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    let at = parts.iter().position(|p| *p == "Cellar")?;
    let formula = *parts.get(at + 1)?;
    parts.get(at + 2)?;
    let plain = !formula.is_empty()
        && !formula.starts_with('-')
        && formula
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '@' | '+'));
    plain.then(|| formula.to_string())
}

// ---------------------------------------------------------------------------
// Commands

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupAction {
    Install,
    Update,
    Uninstall,
}

/// One package-manager command, before its program is located.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetupCommand {
    pub manager: Manager,
    pub args: Vec<String>,
}

impl SetupCommand {
    fn new(manager: Manager, args: &[&str]) -> Self {
        SetupCommand {
            manager,
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }

    /// The command as the person would type it, for display only.
    pub fn display(&self) -> String {
        let mut text = self.manager.program().to_string();
        for arg in &self.args {
            text.push(' ');
            text.push_str(arg);
        }
        text
    }
}

/// The official install command for each package manager.
pub fn install_command(manager: Manager) -> SetupCommand {
    match manager {
        Manager::Homebrew => SetupCommand::new(manager, &["install", "rtk"]),
        Manager::Winget => SetupCommand::new(manager, &["install", WINGET_ID]),
        // `--branch master` is the release branch (master = tag v1.3.0 when
        // checked). Without it Cargo builds `develop`, the default branch.
        Manager::Cargo => SetupCommand::new(
            manager,
            &["install", "--git", REPO_URL, "--branch", "master", "rtk"],
        ),
    }
}

/// How to update an RTK installed by `method`, when a package manager can.
pub fn update_command(method: &Method) -> Option<SetupCommand> {
    match method {
        Method::Homebrew { formula } => {
            Some(SetupCommand::new(Manager::Homebrew, &["upgrade", formula]))
        }
        Method::Winget => Some(SetupCommand::new(Manager::Winget, &["upgrade", WINGET_ID])),
        // Cargo reinstalls a Git package when the branch has moved and says
        // "already installed" otherwise (checked with Cargo 1.97).
        Method::Cargo => Some(install_command(Manager::Cargo)),
        Method::Script | Method::Other => None,
    }
}

/// How to remove an RTK installed by `method`, from the "Uninstall" section of
/// RTK's installation guide.
pub fn uninstall_command(method: &Method) -> Option<SetupCommand> {
    match method {
        Method::Homebrew { formula } => Some(SetupCommand::new(
            Manager::Homebrew,
            &["uninstall", formula],
        )),
        Method::Winget => Some(SetupCommand::new(
            Manager::Winget,
            &["uninstall", WINGET_ID],
        )),
        Method::Cargo => Some(SetupCommand::new(Manager::Cargo, &["uninstall", "rtk"])),
        Method::Script | Method::Other => None,
    }
}

/// Package managers this system can use to install RTK, with their paths.
pub fn available_managers() -> Vec<(Manager, PathBuf)> {
    let candidates: &[Manager] = if cfg!(windows) {
        &[Manager::Winget, Manager::Cargo]
    } else {
        &[Manager::Homebrew, Manager::Cargo]
    };
    candidates
        .iter()
        .filter_map(|m| process::find_program(m.program()).map(|path| (*m, path)))
        .collect()
}

// ---------------------------------------------------------------------------
// Choosing the command for the RTK that is there now

/// Where the RTK on `PATH` is and how it got there.
#[derive(Debug, Clone, Serialize)]
pub struct Installed {
    pub path: PathBuf,
    pub method: Method,
}

/// The confirmed RTK on `PATH`, with its install method. `None` when RTK is
/// missing or the program called `rtk` is something else.
pub fn installed(status: &RtkStatus, places: &Places) -> Option<Installed> {
    let path = status.probe.path.as_ref()?;
    if status.identity != Some(Identity::Confirmed) {
        return None;
    }
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.clone());
    Some(Installed {
        path: path.clone(),
        method: detect_method(path, &resolved, places),
    })
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SetupError {
    #[error("RTK is already installed")]
    AlreadyInstalled,
    #[error("RTK is not installed")]
    NotInstalled,
    #[error("the program called rtk is not RTK: {0}")]
    NotRtk(String),
    #[error("this RTK was not installed by a package manager the app can run")]
    ManualMethod,
    #[error("turn RTK off for every agent before removing it")]
    HooksOn,
    #[error("{0} was not found")]
    NoManager(&'static str),
}

impl SetupError {
    pub fn code(&self) -> &'static str {
        match self {
            SetupError::AlreadyInstalled => "rtk.already_installed",
            SetupError::NotInstalled => "rtk.missing",
            SetupError::NotRtk(_) => "rtk.not_rtk",
            SetupError::ManualMethod => "rtk.manual_method",
            SetupError::HooksOn => "rtk.hooks_on",
            SetupError::NoManager(_) => "rtk.no_manager",
        }
    }
}

/// The program and arguments for `action`, decided from the current status
/// only; the interface never sends a command. `manager` is the person's
/// choice for an install and is ignored otherwise.
pub fn command_for(
    action: SetupAction,
    manager: Option<Manager>,
    status: &RtkStatus,
    available: &[(Manager, PathBuf)],
    places: &Places,
) -> Result<(PathBuf, SetupCommand), SetupError> {
    if let Some(Identity::NotRtk { detail }) = &status.identity {
        return Err(SetupError::NotRtk(detail.clone()));
    }
    let command = match action {
        SetupAction::Install => {
            if status.probe.path.is_some() {
                return Err(SetupError::AlreadyInstalled);
            }
            install_command(manager.ok_or(SetupError::ManualMethod)?)
        }
        SetupAction::Update | SetupAction::Uninstall => {
            let found = installed(status, places).ok_or(SetupError::NotInstalled)?;
            if action == SetupAction::Uninstall
                && status.hooks.iter().any(|h| h.state != HookState::Inactive)
            {
                return Err(SetupError::HooksOn);
            }
            let command = if action == SetupAction::Update {
                update_command(&found.method)
            } else {
                uninstall_command(&found.method)
            };
            command.ok_or(SetupError::ManualMethod)?
        }
    };
    let program = available
        .iter()
        .find(|(m, _)| *m == command.manager)
        .map(|(_, path)| path.clone())
        .ok_or(SetupError::NoManager(command.manager.program()))?;
    Ok((program, command))
}

/// What the app knew about RTK, for comparing before and after a command.
pub fn seen(status: &RtkStatus) -> Seen {
    Seen {
        path: status.probe.path.clone(),
        version: match &status.probe.state {
            ProbeState::Found { version } => Some(version.clone()),
            _ => None,
        },
        confirmed: status.identity == Some(Identity::Confirmed),
    }
}

// ---------------------------------------------------------------------------
// Versions

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// `X.Y.Z`, optionally after a `v`, with nothing else.
fn exact_version(text: &str) -> Option<Version> {
    let text = text.strip_prefix('v').unwrap_or(text);
    let mut parts = text.split('.');
    let mut next = || -> Option<u64> {
        let part = parts.next()?;
        (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse().ok())
            .flatten()
    };
    let version = Version {
        major: next()?,
        minor: next()?,
        patch: next()?,
    };
    parts.next().is_none().then_some(version)
}

/// The version in `rtk --version` output, such as `rtk 1.3.0`.
pub fn parse_version(text: &str) -> Option<Version> {
    text.split_whitespace().find_map(exact_version)
}

/// The newest release tag in `git ls-remote --tags --refs` output. Tags with
/// a suffix (`-rc.1`) are not releases and are skipped.
pub fn latest_release(ls_remote: &str) -> Option<Version> {
    ls_remote
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter_map(|reference| reference.strip_prefix("refs/tags/"))
        .filter(|tag| tag.starts_with('v'))
        .filter_map(exact_version)
        .max()
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheck {
    pub installed: Option<Version>,
    pub latest: Version,
    pub update_available: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("git is needed to read RTK's releases")]
    NoGit,
    #[error("could not read RTK's releases: {0}")]
    Failed(String),
    #[error("RTK's repository listed no release tag")]
    NoRelease,
    #[error("{0}")]
    Core(#[from] crate::CoreError),
}

impl CheckError {
    pub fn code(&self) -> &'static str {
        match self {
            CheckError::NoGit => "rtk.no_git",
            CheckError::Failed(_) => "rtk.check_failed",
            CheckError::NoRelease => "rtk.no_release",
            CheckError::Core(e) => e.code(),
        }
    }
}

/// Reads the release tags of `rtk-ai/rtk` with `git ls-remote`, which needs
/// no account and sends nothing about the person or their projects.
pub fn check_latest(
    git: &Path,
    installed_version: Option<&str>,
) -> Result<UpdateCheck, CheckError> {
    let out = process::run(
        &Invocation::new(git)
            .args(["ls-remote", "--tags", "--refs"])
            .arg(format!("{REPO_URL}.git"))
            .env("GIT_TERMINAL_PROMPT", "0")
            .timeout(LS_REMOTE_TIMEOUT),
    )?;
    if !out.success() {
        let detail = out
            .stderr
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim();
        return Err(CheckError::Failed(detail.to_string()));
    }
    let latest = latest_release(&out.stdout).ok_or(CheckError::NoRelease)?;
    let installed = installed_version.and_then(parse_version);
    Ok(UpdateCheck {
        installed,
        latest,
        update_available: installed.is_some_and(|v| v < latest),
    })
}

// ---------------------------------------------------------------------------
// What the command achieved, read from RTK itself afterwards

/// What the person sees after the terminal command ends. Only a fresh check
/// of `rtk --version` and `rtk gain` decides it, never the exit code alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    /// RTK answers `rtk gain` now.
    Installed {
        version: String,
        path: PathBuf,
    },
    /// The command succeeded but the app cannot see `rtk` on its `PATH` yet.
    NotFoundYet,
    Updated {
        from: String,
        to: String,
    },
    /// Same version as before.
    Unchanged {
        version: String,
    },
    /// No `rtk` on `PATH` any more.
    Removed,
    /// An `rtk` is still on `PATH` (another copy, or the removal failed).
    StillPresent {
        path: PathBuf,
    },
    /// The command failed and nothing changed that the app can see.
    Failed {
        code: Option<u32>,
    },
}

/// What the app knew about RTK before and after the command.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    pub path: Option<PathBuf>,
    pub version: Option<String>,
    pub confirmed: bool,
}

pub fn outcome(action: SetupAction, exit: Option<u32>, before: &Seen, after: &Seen) -> Outcome {
    let ok = exit == Some(0);
    match action {
        SetupAction::Install => match (&after.path, &after.version, after.confirmed) {
            (Some(path), Some(version), true) if before.version.is_none() || ok => {
                Outcome::Installed {
                    version: version.clone(),
                    path: path.clone(),
                }
            }
            _ if ok => Outcome::NotFoundYet,
            _ => Outcome::Failed { code: exit },
        },
        SetupAction::Update => match (&before.version, &after.version, after.confirmed) {
            (Some(from), Some(to), true) if from != to => Outcome::Updated {
                from: from.clone(),
                to: to.clone(),
            },
            (_, Some(version), true) if ok => Outcome::Unchanged {
                version: version.clone(),
            },
            _ => Outcome::Failed { code: exit },
        },
        SetupAction::Uninstall => match &after.path {
            None => Outcome::Removed,
            Some(path) if ok || after.path != before.path => {
                Outcome::StillPresent { path: path.clone() }
            }
            Some(_) => Outcome::Failed { code: exit },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places() -> Places {
        Places {
            cargo_bin: Some(PathBuf::from("/home/ana/.cargo/bin")),
            script_dir: Some(PathBuf::from("/home/ana/.local/bin")),
        }
    }

    #[test]
    fn install_method_from_the_binary_path() {
        let method = |p: &str, r: &str| detect_method(Path::new(p), Path::new(r), &places());
        assert_eq!(
            method(
                "/opt/homebrew/bin/rtk",
                "/opt/homebrew/Cellar/rtk/1.3.0/bin/rtk"
            ),
            Method::Homebrew {
                formula: "rtk".into()
            }
        );
        assert_eq!(
            method(
                "/usr/local/bin/rtk",
                "/usr/local/Cellar/rtk-oss/1.3.0/bin/rtk"
            ),
            Method::Homebrew {
                formula: "rtk-oss".into()
            }
        );
        assert_eq!(
            method(
                "/home/linuxbrew/.linuxbrew/bin/rtk",
                "/home/linuxbrew/.linuxbrew/Cellar/rtk/1.3.0/bin/rtk"
            ),
            Method::Homebrew {
                formula: "rtk".into()
            }
        );
        assert_eq!(
            method("/home/ana/.cargo/bin/rtk", "/home/ana/.cargo/bin/rtk"),
            Method::Cargo
        );
        assert_eq!(
            method("/home/ana/.local/bin/rtk", "/home/ana/.local/bin/rtk"),
            Method::Script
        );
        assert_eq!(
            method(
                r"C:\Users\Ana\AppData\Local\Microsoft\WinGet\Links\rtk.exe",
                r"C:\Users\Ana\AppData\Local\Microsoft\WinGet\Packages\rtk-ai.rtk_x\rtk.exe"
            ),
            Method::Winget
        );
        assert_eq!(method("/usr/bin/rtk", "/usr/bin/rtk"), Method::Other);
        // A folder named Cellar with no version under it is not Homebrew.
        assert_eq!(method("/srv/Cellar/rtk", "/srv/Cellar/rtk"), Method::Other);
        // A formula name that could pass as an option is never used.
        assert_eq!(
            method("/x/Cellar/--force/1/bin/rtk", "/x/Cellar/--force/1/bin/rtk"),
            Method::Other
        );
    }

    #[test]
    fn official_commands() {
        let display = |c: SetupCommand| c.display();
        assert_eq!(
            display(install_command(Manager::Homebrew)),
            "brew install rtk"
        );
        assert_eq!(
            display(install_command(Manager::Winget)),
            "winget install rtk-ai.rtk"
        );
        assert_eq!(
            display(install_command(Manager::Cargo)),
            "cargo install --git https://github.com/rtk-ai/rtk --branch master rtk"
        );
        let brew = Method::Homebrew {
            formula: "rtk-oss".into(),
        };
        assert_eq!(
            display(update_command(&brew).unwrap()),
            "brew upgrade rtk-oss"
        );
        assert_eq!(
            display(uninstall_command(&brew).unwrap()),
            "brew uninstall rtk-oss"
        );
        assert_eq!(
            display(update_command(&Method::Winget).unwrap()),
            "winget upgrade rtk-ai.rtk"
        );
        assert_eq!(
            display(uninstall_command(&Method::Winget).unwrap()),
            "winget uninstall rtk-ai.rtk"
        );
        assert_eq!(
            update_command(&Method::Cargo),
            Some(install_command(Manager::Cargo))
        );
        assert_eq!(
            display(uninstall_command(&Method::Cargo).unwrap()),
            "cargo uninstall rtk"
        );
        assert_eq!(update_command(&Method::Script), None);
        assert_eq!(uninstall_command(&Method::Other), None);
        // Never the crates.io package of the same name.
        assert!(
            install_command(Manager::Cargo)
                .args
                .contains(&"--git".to_string())
        );
    }

    #[test]
    fn versions() {
        let v = |a, b, c| Version {
            major: a,
            minor: b,
            patch: c,
        };
        assert_eq!(parse_version("rtk 1.3.0"), Some(v(1, 3, 0)));
        assert_eq!(parse_version("rtk 0.49.0\n"), Some(v(0, 49, 0)));
        assert_eq!(parse_version("rtk"), None);
        assert_eq!(parse_version("rtk 1.3"), None);
        let ls = "b3693b49c56ce2bf8d6529600a8a586345a6f226\trefs/tags/v1.3.0\n\
                  aaaa\trefs/tags/v1.10.0-rc.1\n\
                  bbbb\trefs/tags/v1.2.1\n\
                  cccc\trefs/tags/v0.9.10\n\
                  dddd\trefs/tags/nightly\n";
        assert_eq!(latest_release(ls), Some(v(1, 3, 0)));
        assert!(v(1, 10, 0) > v(1, 9, 9));
        assert_eq!(latest_release(""), None);
    }

    fn status(path: Option<&str>, identity: Option<Identity>, hooks: &[HookState]) -> RtkStatus {
        use crate::integrations::rtk::AgentHook;
        use crate::tools::{Probe, Tool};
        RtkStatus {
            probe: Probe {
                tool: Tool::Rtk,
                path: path.map(PathBuf::from),
                state: match path {
                    Some(_) => ProbeState::Found {
                        version: "rtk 1.3.0".into(),
                    },
                    None => ProbeState::Missing,
                },
                checked_at: 0,
            },
            identity,
            savings: None,
            hooks: hooks
                .iter()
                .zip([crate::agents::Agent::Claude, crate::agents::Agent::Codex])
                .map(|(state, agent)| AgentHook {
                    agent,
                    state: *state,
                    lines: Vec::new(),
                    error: None,
                })
                .collect(),
        }
    }

    #[test]
    fn the_command_comes_from_the_status_never_from_the_interface() {
        use SetupAction::*;
        let all = [
            (Manager::Homebrew, PathBuf::from("/opt/homebrew/bin/brew")),
            (Manager::Cargo, PathBuf::from("/home/ana/.cargo/bin/cargo")),
        ];
        let missing = status(None, None, &[]);
        let (program, command) =
            command_for(Install, Some(Manager::Homebrew), &missing, &all, &places()).unwrap();
        assert_eq!(program, PathBuf::from("/opt/homebrew/bin/brew"));
        assert_eq!(command.display(), "brew install rtk");
        assert_eq!(
            command_for(Install, Some(Manager::Winget), &missing, &all, &places()),
            Err(SetupError::NoManager("winget"))
        );
        assert_eq!(
            command_for(Install, None, &missing, &all, &places()),
            Err(SetupError::ManualMethod)
        );
        assert_eq!(
            command_for(Update, None, &missing, &all, &places()),
            Err(SetupError::NotInstalled)
        );

        let cargo_rtk = status(
            Some("/home/ana/.cargo/bin/rtk"),
            Some(Identity::Confirmed),
            &[HookState::Inactive, HookState::Inactive],
        );
        assert_eq!(
            command_for(Install, Some(Manager::Cargo), &cargo_rtk, &all, &places()),
            Err(SetupError::AlreadyInstalled)
        );
        let (_, update) = command_for(Update, None, &cargo_rtk, &all, &places()).unwrap();
        assert_eq!(update, install_command(Manager::Cargo));
        let (_, remove) = command_for(Uninstall, None, &cargo_rtk, &all, &places()).unwrap();
        assert_eq!(remove.display(), "cargo uninstall rtk");

        // Removing RTK while a hook still calls it would break the agent.
        for state in [HookState::Active, HookState::Partial, HookState::Unknown] {
            let on = status(
                Some("/home/ana/.cargo/bin/rtk"),
                Some(Identity::Confirmed),
                &[HookState::Inactive, state],
            );
            assert_eq!(
                command_for(Uninstall, None, &on, &all, &places()),
                Err(SetupError::HooksOn)
            );
        }

        let script = status(
            Some("/home/ana/.local/bin/rtk"),
            Some(Identity::Confirmed),
            &[HookState::Inactive, HookState::Inactive],
        );
        assert_eq!(
            command_for(Update, None, &script, &all, &places()),
            Err(SetupError::ManualMethod)
        );

        let other = status(
            Some("/home/ana/.cargo/bin/rtk"),
            Some(Identity::NotRtk {
                detail: "unrecognized subcommand 'gain'".into(),
            }),
            &[],
        );
        assert!(matches!(
            command_for(Uninstall, None, &other, &all, &places()),
            Err(SetupError::NotRtk(_))
        ));
        assert!(matches!(
            command_for(Install, Some(Manager::Cargo), &other, &all, &places()),
            Err(SetupError::NotRtk(_))
        ));
    }

    fn seen(path: Option<&str>, version: Option<&str>) -> Seen {
        Seen {
            path: path.map(PathBuf::from),
            version: version.map(String::from),
            confirmed: version.is_some(),
        }
    }

    #[test]
    fn outcomes_come_from_the_check_after() {
        use SetupAction::*;
        let none = seen(None, None);
        let old = seen(Some("/b/rtk"), Some("rtk 1.2.1"));
        let new = seen(Some("/b/rtk"), Some("rtk 1.3.0"));
        assert!(matches!(
            outcome(Install, Some(0), &none, &new),
            Outcome::Installed { .. }
        ));
        assert_eq!(
            outcome(Install, Some(0), &none, &none),
            Outcome::NotFoundYet
        );
        assert_eq!(
            outcome(Install, Some(1), &none, &none),
            Outcome::Failed { code: Some(1) }
        );
        // Exit code 0 is not enough: the binary found must be RTK.
        let not_rtk = Seen {
            confirmed: false,
            ..new.clone()
        };
        assert_eq!(
            outcome(Install, Some(0), &none, &not_rtk),
            Outcome::NotFoundYet
        );
        assert_eq!(
            outcome(Update, Some(0), &old, &new),
            Outcome::Updated {
                from: "rtk 1.2.1".into(),
                to: "rtk 1.3.0".into()
            }
        );
        assert_eq!(
            outcome(Update, Some(0), &new, &new),
            Outcome::Unchanged {
                version: "rtk 1.3.0".into()
            }
        );
        assert_eq!(
            outcome(Update, Some(1), &new, &new),
            Outcome::Failed { code: Some(1) }
        );
        assert_eq!(outcome(Uninstall, Some(0), &new, &none), Outcome::Removed);
        assert_eq!(
            outcome(
                Uninstall,
                Some(0),
                &new,
                &seen(Some("/other/rtk"), Some("rtk 1.0.0"))
            ),
            Outcome::StillPresent {
                path: PathBuf::from("/other/rtk")
            }
        );
        assert_eq!(
            outcome(Uninstall, Some(1), &new, &new),
            Outcome::Failed { code: Some(1) }
        );
    }
}
