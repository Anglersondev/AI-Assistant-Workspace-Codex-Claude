//! Codex CLI and Claude Code adapters: sign-in state, what the installed
//! version accepts, and the exact command for a session.

pub mod auth;
pub mod capabilities;
pub mod launch;

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::process::{self, Invocation};
use auth::AuthStatus;
use capabilities::{ClaudeCapabilities, CodexCapabilities};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Codex,
    Claude,
}

impl Agent {
    pub fn program_name(self) -> &'static str {
        match self {
            Agent::Codex => "codex",
            Agent::Claude => "claude",
        }
    }
}

const STATUS_TIMEOUT: Duration = Duration::from_secs(15);
const HELP_TIMEOUT: Duration = Duration::from_secs(15);
const CATALOG_TIMEOUT: Duration = Duration::from_secs(30);

/// Adds an account's variables (`accounts::Account::env`) to a call.
pub fn with_env(mut call: Invocation, env: &[(String, String)]) -> Invocation {
    for (name, value) in env {
        call = call.env(name, value);
    }
    call
}

/// Reads the sign-in state with the CLI's own status command. `env` holds the
/// account's folder variable, or nothing for the default folder.
pub fn auth_status(agent: Agent, program: &Path, env: &[(String, String)]) -> AuthStatus {
    let call = match agent {
        Agent::Codex => Invocation::new(program).args(["login", "status"]),
        Agent::Claude => Invocation::new(program).args(["auth", "status", "--json"]),
    }
    .timeout(STATUS_TIMEOUT);
    let call = with_env(call, env);
    match process::run(&call) {
        Ok(out) => match agent {
            Agent::Codex => auth::from_codex_login_status(&out),
            Agent::Claude => auth::from_claude_auth_status(&out),
        },
        Err(error) => AuthStatus {
            state: auth::AuthState::Unknown,
            method: None,
            detail: error.to_string(),
        },
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "agent", rename_all = "lowercase")]
pub enum Capabilities {
    Codex(CodexCapabilities),
    Claude(ClaudeCapabilities),
}

/// What could not be read, kept so the interface can say why a list is empty.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CapabilityReport {
    pub capabilities: Capabilities,
    pub problems: Vec<String>,
}

/// Reads options from `--help` and, for Codex, the model catalog, which can
/// depend on the account signed in (`env`).
pub fn read_capabilities(
    agent: Agent,
    program: &Path,
    env: &[(String, String)],
) -> CapabilityReport {
    let mut problems = Vec::new();
    let help = read_text(
        &with_env(
            Invocation::new(program).arg("--help").timeout(HELP_TIMEOUT),
            env,
        ),
        &mut problems,
    );
    let capabilities = match agent {
        Agent::Codex => {
            let mut caps = capabilities::parse_codex_help(&help);
            let catalog = read_text(
                &with_env(
                    Invocation::new(program)
                        .args(["debug", "models"])
                        .timeout(CATALOG_TIMEOUT),
                    env,
                ),
                &mut problems,
            );
            if !catalog.is_empty() {
                match capabilities::parse_codex_models(&catalog) {
                    Ok(models) => caps.models = models,
                    Err(error) => problems.push(format!("codex debug models: {error}")),
                }
            }
            Capabilities::Codex(caps)
        }
        Agent::Claude => Capabilities::Claude(capabilities::parse_claude_help(&help)),
    };
    CapabilityReport {
        capabilities,
        problems,
    }
}

fn read_text(call: &Invocation, problems: &mut Vec<String>) -> String {
    let label = std::iter::once(
        call.program
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    )
    .chain(call.args.iter().map(|a| a.to_string_lossy().into_owned()))
    .collect::<Vec<_>>()
    .join(" ");
    match process::run(call) {
        Ok(out) if out.success() => out.stdout,
        Ok(out) => {
            problems.push(format!("{label}: exit {:?}", out.code));
            String::new()
        }
        Err(error) => {
            problems.push(format!("{label}: {error}"));
            String::new()
        }
    }
}
