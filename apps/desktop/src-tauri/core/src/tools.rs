//! Finds the command-line tools the app works with and reads their versions.
//!
//! This only answers "is it there, where, and which version". Login, plugin
//! and hook checks belong to the agent and integration modules.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::process::{self, Invocation};

/// Tools shown on the overview, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    Codex,
    Claude,
    Rtk,
    Git,
    Python,
}

impl Tool {
    pub const ALL: [Tool; 5] = [
        Tool::Codex,
        Tool::Claude,
        Tool::Rtk,
        Tool::Git,
        Tool::Python,
    ];

    /// Program names tried in order.
    fn programs(self) -> &'static [&'static str] {
        match self {
            Tool::Codex => &["codex"],
            Tool::Claude => &["claude"],
            Tool::Rtk => &["rtk"],
            Tool::Git => &["git"],
            Tool::Python => &["python3", "python"],
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ProbeState {
    /// Not on `PATH`.
    Missing,
    /// Found and `--version` answered.
    Found { version: String },
    /// Found, but `--version` failed or timed out. The detail is shown as is.
    Unreadable { detail: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct Probe {
    pub tool: Tool,
    pub path: Option<PathBuf>,
    #[serde(flatten)]
    pub state: ProbeState,
    /// Seconds since the Unix epoch when this check ran.
    pub checked_at: u64,
}

const VERSION_TIMEOUT: Duration = Duration::from_secs(8);

/// Where the tool is on the inherited `PATH`, without running it.
pub fn locate(tool: Tool) -> Option<PathBuf> {
    tool.programs()
        .iter()
        .find_map(|name| process::find_program(name))
}

/// Checks one tool on the inherited `PATH`.
pub fn probe(tool: Tool) -> Probe {
    probe_at(tool, locate(tool))
}

/// Checks one tool on an explicit search path.
pub fn probe_in(tool: Tool, search_path: &OsStr, cwd: &Path) -> Probe {
    let found = tool
        .programs()
        .iter()
        .find_map(|name| process::find_program_in(name, search_path, cwd));
    probe_at(tool, found)
}

fn probe_at(tool: Tool, path: Option<PathBuf>) -> Probe {
    let state = match &path {
        None => ProbeState::Missing,
        Some(program) => read_version(program),
    };
    Probe {
        tool,
        path,
        state,
        checked_at: now(),
    }
}

fn read_version(program: &Path) -> ProbeState {
    let call = Invocation::new(program)
        .arg("--version")
        .timeout(VERSION_TIMEOUT);
    match process::run(&call) {
        Ok(out) if out.success() => {
            match first_line(&out.stdout).or_else(|| first_line(&out.stderr)) {
                Some(line) => ProbeState::Found { version: line },
                None => ProbeState::Unreadable {
                    detail: "empty --version output".into(),
                },
            }
        }
        Ok(out) => ProbeState::Unreadable {
            detail: first_line(&out.stderr)
                .or_else(|| first_line(&out.stdout))
                .unwrap_or_else(|| format!("exit code {:?}", out.code)),
        },
        Err(error) => ProbeState::Unreadable {
            detail: error.to_string(),
        },
    }
}

/// First non-empty line, trimmed, at most 200 characters.
fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.chars().take(200).collect())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::first_line;

    #[test]
    fn first_line_skips_blank_lines_and_trims() {
        assert_eq!(
            first_line("\n  codex-cli 0.177.4  \nmore"),
            Some("codex-cli 0.177.4".into())
        );
        assert_eq!(first_line("   \n\n"), None);
    }
}
