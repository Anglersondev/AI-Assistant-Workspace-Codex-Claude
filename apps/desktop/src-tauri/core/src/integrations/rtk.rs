//! RTK (github.com/rtk-ai/rtk): which binary it is, whether its hook is active
//! for each agent and how much it reports saving. Everything is read from
//! RTK's own commands; the app never decides "active" by searching config
//! files for a word.
//!
//! Output formats were taken from RTK 1.3.0, the latest release (`master`,
//! tag v1.3.0, b3693b4), and from the `develop` branch (771733e, 0.49.0 in
//! its Cargo.toml). Both print the same text; the evidence is kept in
//! `docs/evidencias/rtk-v1.3.0-2026-12-13` and `docs/evidencias/rtk-2026-12-13`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::backup::{self, FileSnapshot};
use crate::process::{self, Invocation, Output};
use crate::tools::{self, Probe, ProbeState, Tool};

const READ_TIMEOUT: Duration = Duration::from_secs(15);
const CHANGE_TIMEOUT: Duration = Duration::from_secs(60);

// ---------------------------------------------------------------------------
// `rtk init --show`

/// The tag RTK prints at the start of each `--show` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// `[ok]`
    Ok,
    /// `[warn]` or `[!!]`
    Warn,
    /// `[--]`
    Missing,
    /// `[FAIL]`
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShowLine {
    pub level: Level,
    /// The rest of the line, as RTK printed it.
    pub text: String,
}

/// Lines of `rtk init [--codex] --show` that start with a status tag.
pub fn parse_show(output: &str) -> Vec<ShowLine> {
    output
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let (level, rest) = [
                ("[ok]", Level::Ok),
                ("[warn]", Level::Warn),
                ("[!!]", Level::Warn),
                ("[--]", Level::Missing),
                ("[FAIL]", Level::Fail),
            ]
            .into_iter()
            .find_map(|(tag, level)| line.strip_prefix(tag).map(|rest| (level, rest)))?;
            Some(ShowLine {
                level,
                text: rest.trim().to_string(),
            })
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HookState {
    /// RTK's own check says the hook is registered where the agent reads it.
    Active,
    /// Some RTK pieces are there but the hook is not (or not completely).
    Partial,
    /// Nothing of RTK for this agent.
    Inactive,
    /// The output did not have the lines this version of the app knows.
    Unknown,
}

fn line<'a>(lines: &'a [ShowLine], label: &str) -> Option<&'a ShowLine> {
    lines.iter().find(|l| {
        l.text
            .strip_prefix(label)
            .is_some_and(|rest| rest.starts_with(':') || rest.starts_with(' '))
    })
}

fn is_ok(line: Option<&ShowLine>) -> bool {
    line.is_some_and(|l| l.level == Level::Ok)
}

/// Claude Code: active only when RTK reports both the hook command and every
/// hook event it needs in `settings.json`. Without a terminal, `rtk init -g`
/// writes RTK.md and CLAUDE.md but skips `settings.json`; that is `Partial`.
pub fn claude_state(lines: &[ShowLine]) -> HookState {
    let Some(hook) = line(lines, "Hook") else {
        return HookState::Unknown;
    };
    let settings = line(lines, "settings.json");
    if hook.level == Level::Ok && is_ok(settings) {
        return HookState::Active;
    }
    let leftovers = hook.level != Level::Missing
        || is_ok(settings)
        || is_ok(line(lines, "RTK.md"))
        || is_ok(line(lines, "Global (~/.claude/CLAUDE.md)"))
        || line(lines, "Global (~/.claude/CLAUDE.md)").is_some_and(|l| l.level == Level::Warn);
    if leftovers {
        HookState::Partial
    } else {
        HookState::Inactive
    }
}

/// Codex CLI: active when RTK reports the global hook in `hooks.json`.
pub fn codex_state(lines: &[ShowLine]) -> HookState {
    let hook = line(lines, "Global hook").or_else(|| line(lines, "Global hooks.json"));
    let Some(hook) = hook else {
        return HookState::Unknown;
    };
    if hook.level == Level::Ok {
        return HookState::Active;
    }
    let leftovers = is_ok(line(lines, "Global RTK.md"))
        || is_ok(line(lines, "Global AGENTS.md"))
        || hook.level == Level::Warn;
    if leftovers {
        HookState::Partial
    } else {
        HookState::Inactive
    }
}

// ---------------------------------------------------------------------------
// `rtk gain --all --format json`

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GainSummary {
    pub total_commands: u64,
    pub total_input: u64,
    pub total_output: u64,
    pub total_saved: u64,
    pub avg_savings_pct: f64,
    #[serde(default)]
    pub total_time_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GainDay {
    pub date: String,
    pub commands: u64,
    pub saved_tokens: u64,
    pub savings_pct: f64,
}

/// What RTK reports having saved. These are RTK's own token estimates, not
/// money; the interface says so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Savings {
    pub summary: GainSummary,
    #[serde(default)]
    pub daily: Vec<GainDay>,
}

pub fn parse_gain(json: &str) -> Option<Savings> {
    serde_json::from_str(json.trim()).ok()
}

// ---------------------------------------------------------------------------
// Status

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Identity {
    /// `rtk gain` answered with RTK's savings report.
    Confirmed,
    /// A program called `rtk` that is not RTK (for example Rust Type Kit).
    NotRtk { detail: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentHook {
    pub agent: Agent,
    pub state: HookState,
    pub lines: Vec<ShowLine>,
    /// Set when `--show` itself failed.
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RtkStatus {
    pub probe: Probe,
    pub identity: Option<Identity>,
    pub savings: Option<Savings>,
    pub hooks: Vec<AgentHook>,
}

fn first_line(out: &Output) -> String {
    out.stderr
        .lines()
        .chain(out.stdout.lines())
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(200).collect())
        .unwrap_or_else(|| format!("exit code {:?}", out.code))
}

fn read_hook(program: &Path, agent: Agent, cwd: &Path, env: &[(String, String)]) -> AgentHook {
    let call = match agent {
        Agent::Claude => Invocation::new(program).args(["init", "--show"]),
        Agent::Codex => Invocation::new(program).args(["init", "--codex", "--show"]),
    }
    .cwd(cwd)
    .timeout(READ_TIMEOUT);
    let call = crate::agents::with_env(call, env);
    match process::run(&call) {
        Ok(out) if out.success() => {
            let lines = parse_show(&out.stdout);
            let state = match agent {
                Agent::Claude => claude_state(&lines),
                Agent::Codex => codex_state(&lines),
            };
            AgentHook {
                agent,
                state,
                lines,
                error: None,
            }
        }
        Ok(out) => AgentHook {
            agent,
            state: HookState::Unknown,
            lines: Vec::new(),
            error: Some(first_line(&out)),
        },
        Err(error) => AgentHook {
            agent,
            state: HookState::Unknown,
            lines: Vec::new(),
            error: Some(error.to_string()),
        },
    }
}

/// Reads identity, savings and both hooks of the RTK at `program`.
/// `cwd` should be the home folder: `--show` also reports files in its
/// working folder, which the app ignores.
pub fn status_of(probe: Probe, cwd: &Path) -> RtkStatus {
    status_as(probe, cwd, &|_| Vec::new())
}

/// `status_of` for an account: each agent's hook is read with the account's
/// folder variable (RTK resolves `CLAUDE_CONFIG_DIR` and `CODEX_HOME`).
/// Savings are RTK's own and the same for every account.
pub fn status_as(
    probe: Probe,
    cwd: &Path,
    env_for: &(dyn Fn(Agent) -> Vec<(String, String)> + Sync),
) -> RtkStatus {
    let Some(program) = probe
        .path
        .clone()
        .filter(|_| matches!(probe.state, ProbeState::Found { .. }))
    else {
        return RtkStatus {
            probe,
            identity: None,
            savings: None,
            hooks: Vec::new(),
        };
    };

    let gain = process::run(
        &Invocation::new(&program)
            .args(["gain", "--all", "--format", "json"])
            .cwd(cwd)
            .timeout(READ_TIMEOUT),
    );
    let (identity, savings) = match &gain {
        Ok(out) if out.success() => match parse_gain(&out.stdout) {
            Some(savings) => (Identity::Confirmed, Some(savings)),
            None => (
                Identity::NotRtk {
                    detail: "rtk gain did not answer with RTK's report".into(),
                },
                None,
            ),
        },
        Ok(out) => (
            Identity::NotRtk {
                detail: first_line(out),
            },
            None,
        ),
        Err(error) => (
            Identity::NotRtk {
                detail: error.to_string(),
            },
            None,
        ),
    };
    if identity != Identity::Confirmed {
        // Never run `init` on a program that is not RTK.
        return RtkStatus {
            probe,
            identity: Some(identity),
            savings: None,
            hooks: Vec::new(),
        };
    }

    let hooks = std::thread::scope(|scope| {
        let handles: Vec<_> = [Agent::Claude, Agent::Codex]
            .into_iter()
            .map(|agent| {
                let program = &program;
                scope.spawn(move || read_hook(program, agent, cwd, &env_for(agent)))
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().ok())
            .collect::<Vec<_>>()
    });
    RtkStatus {
        probe,
        identity: Some(identity),
        savings,
        hooks,
    }
}

/// Folder RTK runs in: the home folder, so `--show` and the previews never
/// look at the app's own folder.
pub fn working_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(std::env::temp_dir)
}

/// Status of the RTK on `PATH`.
pub fn status() -> RtkStatus {
    status_of(tools::probe(Tool::Rtk), &working_dir())
}

// ---------------------------------------------------------------------------
// Turning the hook on and off

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookAction {
    Enable,
    Disable,
}

/// Official arguments for each change (see `docs/integracoes.md`).
/// Claude gets `--auto-patch`: without a terminal RTK answers "no" to patching
/// `settings.json` and the hook stays off. The person sees the preview, which
/// lists `settings.json`, before authorizing.
pub fn action_args(agent: Agent, action: HookAction, dry_run: bool) -> Vec<&'static str> {
    let mut args = vec!["init", "-g"];
    match (agent, action) {
        (Agent::Claude, HookAction::Enable) => args.push("--auto-patch"),
        (Agent::Claude, HookAction::Disable) => args.push("--uninstall"),
        (Agent::Codex, HookAction::Enable) => args.push("--codex"),
        (Agent::Codex, HookAction::Disable) => args.extend(["--codex", "--uninstall"]),
    }
    if dry_run {
        args.push("--dry-run");
    }
    args
}

/// Every `--flag` that `rtk init --help` lists.
pub fn parse_flags(help: &str) -> BTreeSet<String> {
    help.split(|c: char| c.is_whitespace() || c == ',' || c == '[' || c == ']' || c == '=')
        .filter(|token| token.starts_with("--") && token.len() > 2)
        .map(|token| {
            token
                .trim_end_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_string()
        })
        .collect()
}

/// Where each agent keeps its configuration, the same way RTK resolves it.
pub fn agent_config_dir(agent: Agent) -> Option<PathBuf> {
    crate::accounts::default_dir(agent)
}

/// Files RTK writes for each agent, always backed up. Measured on RTK 1.3.0
/// and 0.49.0 (`docs/evidencias/rtk-v1.3.0-2026-12-13/files-written.txt`).
/// The `.bak` files are RTK's own copies, written without a mention in the
/// preview; backing them up lets "Undo" return to exactly the earlier state.
pub fn known_files(agent: Agent, config_dir: &Path) -> Vec<PathBuf> {
    let names: &[&str] = match agent {
        Agent::Claude => &["settings.json", "settings.json.bak", "CLAUDE.md", "RTK.md"],
        Agent::Codex => &["hooks.json", "hooks.json.bak", "AGENTS.md", "RTK.md"],
    };
    names.iter().map(|n| config_dir.join(n)).collect()
}

/// Absolute paths named in a `--dry-run` preview. RTK prints each path at the
/// end of its line, after a space.
pub fn paths_in_preview(preview: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for line in preview.lines() {
        let start = line.char_indices().find(|&(i, c)| {
            i > 0
                && line[..i].ends_with(' ')
                && (c == '/' || (c.is_ascii_alphabetic() && line[i..].get(1..3) == Some(":\\")))
        });
        if let Some((i, _)) = start {
            let candidate = PathBuf::from(line[i..].trim());
            if candidate.is_absolute() && !found.contains(&candidate) {
                found.push(candidate);
            }
        }
    }
    found
}

/// A change the person has seen but not yet authorized.
#[derive(Debug, Clone)]
pub struct HookPlan {
    pub agent: Agent,
    pub action: HookAction,
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// RTK's own `--dry-run` output.
    pub preview: String,
    pub files: Vec<FileSnapshot>,
    /// The account's folder variable, used again when the plan is applied.
    pub env: Vec<(String, String)>,
}

#[derive(Debug, thiserror::Error)]
pub enum RtkError {
    #[error("RTK is not installed")]
    Missing,
    #[error("the program called rtk is not RTK: {0}")]
    NotRtk(String),
    #[error("this RTK version does not have {0}; update RTK")]
    MissingFlag(String),
    #[error("RTK preview failed: {0}")]
    PreviewFailed(String),
    #[error("files changed after the preview: {0}")]
    Changed(String),
    #[error("{0}")]
    Core(#[from] crate::CoreError),
}

impl RtkError {
    pub fn code(&self) -> &'static str {
        match self {
            RtkError::Missing => "rtk.missing",
            RtkError::NotRtk(_) => "rtk.not_rtk",
            RtkError::MissingFlag(_) => "rtk.missing_flag",
            RtkError::PreviewFailed(_) => "rtk.preview_failed",
            RtkError::Changed(_) => "rtk.changed",
            RtkError::Core(e) => e.code(),
        }
    }
}

/// Runs RTK's own preview and snapshots the files it will touch. Writes nothing.
pub fn plan(
    program: &Path,
    agent: Agent,
    action: HookAction,
    config_dir: &Path,
    cwd: &Path,
) -> Result<HookPlan, RtkError> {
    plan_as(program, agent, action, config_dir, cwd, &[])
}

/// `plan` for an account: `config_dir` is the account's folder and `env`
/// its variable, so RTK previews and later writes that folder.
pub fn plan_as(
    program: &Path,
    agent: Agent,
    action: HookAction,
    config_dir: &Path,
    cwd: &Path,
    env: &[(String, String)],
) -> Result<HookPlan, RtkError> {
    let help = process::run(
        &Invocation::new(program)
            .args(["init", "--help"])
            .timeout(READ_TIMEOUT),
    )?;
    let flags = parse_flags(&help.stdout);
    for flag in action_args(agent, action, true)
        .into_iter()
        .filter(|a| a.starts_with("--"))
    {
        if !flags.contains(flag) {
            return Err(RtkError::MissingFlag(flag.to_string()));
        }
    }

    let preview = process::run(&crate::agents::with_env(
        Invocation::new(program)
            .args(action_args(agent, action, true))
            .cwd(cwd)
            .timeout(READ_TIMEOUT),
        env,
    ))?;
    if !preview.success() {
        return Err(RtkError::PreviewFailed(first_line(&preview)));
    }
    let text = if preview.stderr.trim().is_empty() {
        preview.stdout.clone()
    } else {
        format!(
            "{}\n{}",
            preview.stdout.trim_end(),
            preview.stderr.trim_end()
        )
    };

    let mut paths = known_files(agent, config_dir);
    for path in paths_in_preview(&text) {
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    let files = backup::snapshot(&paths)?;
    Ok(HookPlan {
        agent,
        action,
        program: program.to_path_buf(),
        args: action_args(agent, action, false)
            .into_iter()
            .map(String::from)
            .collect(),
        cwd: cwd.to_path_buf(),
        preview: text,
        files,
        env: env.to_vec(),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyReport {
    pub backup_id: String,
    pub exit_code: Option<i32>,
    /// RTK's own output, as printed.
    pub output: String,
    /// What `--show` says after the change.
    pub after: AgentHook,
    /// `after.state` is what the action was meant to produce.
    pub confirmed: bool,
}

/// Applies an authorized plan: refuses if any file changed since the preview,
/// stores the backup, runs the official command and checks the result with
/// `--show`.
pub fn apply(plan: &HookPlan, backups_root: &Path) -> Result<ApplyReport, RtkError> {
    let changed = backup::changed_since(&plan.files);
    if !changed.is_empty() {
        let list: Vec<String> = changed.iter().map(|p| p.display().to_string()).collect();
        return Err(RtkError::Changed(list.join(", ")));
    }
    let label = format!(
        "rtk-{}-{}",
        match plan.action {
            HookAction::Enable => "enable",
            HookAction::Disable => "disable",
        },
        plan.agent.program_name()
    );
    let mut command: Vec<String> = plan.env.iter().map(|(n, v)| format!("{n}={v}")).collect();
    command.push(plan.program.display().to_string());
    command.extend(plan.args.iter().cloned());
    let backup_id = backup::create(backups_root, &label, &command, &plan.files)?;

    let out = process::run(&crate::agents::with_env(
        Invocation::new(&plan.program)
            .args(&plan.args)
            .cwd(&plan.cwd)
            .timeout(CHANGE_TIMEOUT),
        &plan.env,
    ))?;
    let output = if out.stderr.trim().is_empty() {
        out.stdout.clone()
    } else {
        format!("{}\n{}", out.stdout.trim_end(), out.stderr.trim_end())
    };
    let after = read_hook(&plan.program, plan.agent, &plan.cwd, &plan.env);
    let confirmed = out.success()
        && match plan.action {
            HookAction::Enable => after.state == HookState::Active,
            HookAction::Disable => after.state == HookState::Inactive,
        };
    Ok(ApplyReport {
        backup_id,
        exit_code: out.code,
        output,
        after,
        confirmed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Outputs of the RTK `develop` branch (0.49.0).
    macro_rules! evidence {
        ($name:literal) => {
            include_str!(concat!(
                "../../../../../../docs/evidencias/rtk-2026-12-13/",
                $name
            ))
        };
    }

    /// Outputs of RTK 1.3.0, the release people install.
    macro_rules! release {
        ($name:literal) => {
            include_str!(concat!(
                "../../../../../../docs/evidencias/rtk-v1.3.0-2026-12-13/",
                $name
            ))
        };
    }

    #[test]
    fn claude_states_from_real_show_output() {
        let state = |text| claude_state(&parse_show(text));
        assert_eq!(
            state(evidence!("show-claude-active.txt")),
            HookState::Active
        );
        // `rtk init -g` without a terminal: RTK.md and CLAUDE.md written,
        // settings.json not patched. RTK itself said "hook registered".
        assert_eq!(
            state(evidence!("show-claude-partial.txt")),
            HookState::Partial
        );
        assert_eq!(
            state(evidence!("show-claude-inactive.txt")),
            HookState::Inactive
        );
    }

    #[test]
    fn codex_states_from_real_show_output() {
        let state = |text| codex_state(&parse_show(text));
        assert_eq!(state(evidence!("show-codex-active.txt")), HookState::Active);
        assert_eq!(
            state(evidence!("show-codex-inactive.txt")),
            HookState::Inactive
        );
    }

    #[test]
    fn states_from_the_rtk_1_3_0_release() {
        let claude = |text| claude_state(&parse_show(text));
        let codex = |text| codex_state(&parse_show(text));
        assert_eq!(release!("version.txt").trim(), "rtk 1.3.0");
        assert_eq!(
            claude(release!("show-claude-inactive.txt")),
            HookState::Inactive
        );
        assert_eq!(
            claude(release!("show-claude-partial.txt")),
            HookState::Partial
        );
        assert_eq!(
            claude(release!("show-claude-active.txt")),
            HookState::Active
        );
        assert_eq!(
            claude(release!("show-claude-after-uninstall.txt")),
            HookState::Inactive
        );
        assert_eq!(
            codex(release!("show-codex-inactive.txt")),
            HookState::Inactive
        );
        // Run from the home folder, `~/.codex` is also RTK's "local" folder.
        assert_eq!(codex(release!("show-codex-active.txt")), HookState::Active);
        assert_eq!(
            codex(release!("show-codex-after-uninstall.txt")),
            HookState::Inactive
        );
    }

    #[cfg(unix)]
    #[test]
    fn release_flags_previews_and_gain() {
        let flags = parse_flags(release!("init-help.txt"));
        for agent in [Agent::Claude, Agent::Codex] {
            for action in [HookAction::Enable, HookAction::Disable] {
                for arg in action_args(agent, action, true) {
                    if arg.starts_with("--") {
                        assert!(flags.contains(arg), "{arg} missing from RTK 1.3.0 --help");
                    }
                }
            }
        }
        let paths = paths_in_preview(release!("dry-run-claude-auto-patch.txt"));
        assert!(paths.contains(&PathBuf::from("/HOME/.claude/settings.json")));
        assert!(paths.contains(&PathBuf::from("/HOME/.config/rtk/filters.toml")));
        let savings = parse_gain(release!("gain-all.json")).unwrap();
        assert_eq!(savings.summary.total_commands, 2);
    }

    #[test]
    fn rtk_own_bak_files_are_backed_up() {
        let measured = release!("files-written.txt");
        for (agent, name) in [
            (Agent::Claude, "settings.json.bak"),
            (Agent::Codex, "hooks.json.bak"),
        ] {
            assert!(measured.contains(name));
            let files = known_files(agent, Path::new("/c"));
            assert!(files.contains(&Path::new("/c").join(name)));
        }
    }

    #[test]
    fn unknown_output_is_not_guessed() {
        assert_eq!(claude_state(&parse_show("hello\n")), HookState::Unknown);
        assert_eq!(codex_state(&parse_show("")), HookState::Unknown);
        // A word in a file is not a hook.
        assert_eq!(
            claude_state(&parse_show("[ok] RTK.md: found\n")),
            HookState::Unknown
        );
    }

    #[test]
    fn legacy_script_hook_is_partial() {
        let text = "[warn] Hook: /h/.claude/hooks/rtk-rewrite.sh (legacy script v3 — run `rtk init -g` to upgrade)\n[ok] settings.json: RTK hooks configured (PreToolUse)\n";
        assert_eq!(claude_state(&parse_show(text)), HookState::Partial);
    }

    #[test]
    fn gain_report_from_real_output() {
        let savings = parse_gain(evidence!("gain-all.json")).expect("parses");
        assert_eq!(savings.summary.total_commands, 2);
        assert_eq!(savings.summary.total_saved, 53);
        assert_eq!(savings.daily.len(), 1);
        assert!(parse_gain("error: unrecognized subcommand 'gain'").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn preview_paths_from_real_dry_runs() {
        assert_eq!(
            paths_in_preview(evidence!("dry-run-claude.txt")),
            [
                "/HOME/.claude/RTK.md",
                "/HOME/.claude/CLAUDE.md",
                "/HOME/.claude/settings.json",
            ]
            .map(PathBuf::from)
        );
        assert_eq!(
            paths_in_preview(evidence!("dry-run-codex.txt")),
            [
                "/HOME/.codex/RTK.md",
                "/HOME/.codex/AGENTS.md",
                "/HOME/.codex/hooks.json",
            ]
            .map(PathBuf::from)
        );
        assert_eq!(
            paths_in_preview(evidence!("dry-run-uninstall-claude.txt")),
            [
                "/HOME/.claude/RTK.md",
                "/HOME/.claude/CLAUDE.md",
                "/HOME/.claude/settings.json",
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn preview_paths_use_native_absolute_paths() {
        let path = if cfg!(windows) {
            r"C:\Users\Company A\.claude\settings.json"
        } else {
            "/home/Company A/.claude/settings.json"
        };
        let preview = format!("Would write {path}\nWould write relative/settings.json\n");
        assert_eq!(paths_in_preview(&preview), vec![PathBuf::from(path)]);
    }

    #[test]
    fn every_flag_the_app_uses_is_in_the_real_help() {
        let flags = parse_flags(evidence!("init-help.txt"));
        for agent in [Agent::Claude, Agent::Codex] {
            for action in [HookAction::Enable, HookAction::Disable] {
                for arg in action_args(agent, action, true) {
                    if arg.starts_with("--") {
                        assert!(flags.contains(arg), "{arg} missing from rtk init --help");
                    }
                }
            }
        }
    }

    #[test]
    fn official_arguments() {
        assert_eq!(
            action_args(Agent::Claude, HookAction::Enable, false),
            ["init", "-g", "--auto-patch"]
        );
        assert_eq!(
            action_args(Agent::Codex, HookAction::Enable, true),
            ["init", "-g", "--codex", "--dry-run"]
        );
        assert_eq!(
            action_args(Agent::Codex, HookAction::Disable, false),
            ["init", "-g", "--codex", "--uninstall"]
        );
    }
}
