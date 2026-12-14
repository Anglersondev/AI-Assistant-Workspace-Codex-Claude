//! Accounts: names, colours and folders, plus each CLI's own sign-in and
//! sign-out run in a terminal inside the account's folder.

use std::path::PathBuf;
use std::sync::Arc;

use aiw_core::accounts::{self, Account, AccountDraft, Store};
use aiw_core::agents::Agent;
use aiw_core::agents::launch::LaunchSpec;
use aiw_core::integrations::rtk;
use serde::{Deserialize, Serialize};
use tauri::State;
use tauri::ipc::Channel;

use super::CommandError;
use super::agents::{account_env, located};
use crate::terminal::{SessionInfo, TerminalEvent, Terminals};

#[derive(Serialize)]
pub struct AccountsView {
    pub accounts: Vec<Account>,
    pub colors: &'static [&'static str],
    /// Each agent's folder when no account is chosen.
    pub default_claude: Option<PathBuf>,
    pub default_codex: Option<PathBuf>,
    /// Variables set for the app that make Claude Code use one credential
    /// whatever the account. Names only.
    pub overriding_env: Vec<&'static str>,
}

#[tauri::command]
pub async fn accounts_view() -> Result<AccountsView, CommandError> {
    tauri::async_runtime::spawn_blocking(|| {
        Ok(AccountsView {
            accounts: Store::at_default()?.list()?,
            colors: accounts::COLORS,
            default_claude: accounts::default_dir(Agent::Claude),
            default_codex: accounts::default_dir(Agent::Codex),
            overriding_env: accounts::overriding_env(),
        })
    })
    .await?
}

#[derive(Serialize)]
pub struct Suggestion {
    pub claude_dir: PathBuf,
    pub codex_dir: PathBuf,
}

/// Folders for a new account named `name` (`~/.claude-<name>`, `~/.codex-<name>`).
#[tauri::command]
pub async fn accounts_suggest(name: String) -> Result<Suggestion, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let existing = Store::at_default()?.list()?;
        let (claude_dir, codex_dir) =
            accounts::suggest_in_home(&name, &existing).ok_or(CommandError {
                code: "no_home".into(),
                detail: "home folder not found".into(),
            })?;
        Ok(Suggestion {
            claude_dir,
            codex_dir,
        })
    })
    .await?
}

#[tauri::command]
pub async fn accounts_save(draft: AccountDraft) -> Result<Account, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(Store::at_default()?.save(draft, &accounts::default_dir)?)
    })
    .await?
}

/// Forgets an account; its folders and sign-in stay on disk.
#[tauri::command]
pub async fn accounts_remove(id: String) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || Ok(Store::at_default()?.remove(&id)?)).await?
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginAction {
    Login,
    Logout,
}

/// How to sign in. Each value is a flag in the CLI's own `--help`
/// (`claude auth login --help` 2.1.346, `codex login --help` 0.177.4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginMethod {
    /// Claude subscription in the browser, or ChatGPT in the browser.
    #[default]
    Default,
    /// Codex `--device-auth`, for when the browser or localhost flow fails.
    DeviceCode,
    /// Claude `--console`: Anthropic Console, API usage billing.
    Console,
    /// Claude `--sso`.
    Sso,
}

/// The official commands: `claude auth login|logout`, `codex login|logout`,
/// with the method's flag. A method the agent does not have is refused.
pub fn login_args(
    agent: Agent,
    action: LoginAction,
    method: LoginMethod,
) -> Result<Vec<&'static str>, CommandError> {
    let refused = || CommandError {
        code: "account.method".into(),
        detail: format!("{method:?} is not a sign-in method of {agent:?}"),
    };
    let base: &[&str] = match (agent, action) {
        (Agent::Claude, LoginAction::Login) => &["auth", "login"],
        (Agent::Claude, LoginAction::Logout) => &["auth", "logout"],
        (Agent::Codex, LoginAction::Login) => &["login"],
        (Agent::Codex, LoginAction::Logout) => &["logout"],
    };
    let flag = match (agent, action, method) {
        (_, _, LoginMethod::Default) => None,
        (_, LoginAction::Logout, _) => return Err(refused()),
        (Agent::Codex, _, LoginMethod::DeviceCode) => Some("--device-auth"),
        (Agent::Claude, _, LoginMethod::Console) => Some("--console"),
        (Agent::Claude, _, LoginMethod::Sso) => Some("--sso"),
        _ => return Err(refused()),
    };
    Ok(base.iter().copied().chain(flag).collect())
}

/// A sign-in or sign-out as `account` (`None` is the default folder).
#[derive(Debug, Clone, Deserialize)]
pub struct LoginRequest {
    pub account: Option<String>,
    pub agent: Agent,
    pub action: LoginAction,
    #[serde(default)]
    pub method: LoginMethod,
}

/// Runs the agent's own sign-in or sign-out in a terminal. The CLI opens the
/// browser and stores the result itself; the app sees only the terminal.
#[tauri::command]
pub async fn account_login_start(
    request: LoginRequest,
    cols: u16,
    rows: u16,
    events: Channel<TerminalEvent>,
    terminals: State<'_, Arc<Terminals>>,
) -> Result<SessionInfo, CommandError> {
    let LoginRequest {
        account,
        agent,
        action,
        method,
    } = request;
    let args = login_args(agent, action, method)?;
    let spec = tauri::async_runtime::spawn_blocking(move || {
        let (program, _) = located(agent)?;
        Ok::<_, CommandError>(LaunchSpec {
            program,
            args: args.iter().map(|a| a.to_string()).collect(),
            cwd: rtk::working_dir(),
            env: account_env(account.as_deref(), agent)?,
        })
    })
    .await??;
    terminals
        .inner()
        .start(&spec, cols, rows, events)
        .map_err(|detail| CommandError {
            code: "terminal.start".into(),
            detail,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_methods_use_each_cli_own_flags() {
        let args = |agent, action, method| login_args(agent, action, method).map_err(|e| e.code);
        assert_eq!(
            args(Agent::Claude, LoginAction::Login, LoginMethod::Default),
            Ok(vec!["auth", "login"])
        );
        assert_eq!(
            args(Agent::Claude, LoginAction::Login, LoginMethod::Console),
            Ok(vec!["auth", "login", "--console"])
        );
        assert_eq!(
            args(Agent::Claude, LoginAction::Login, LoginMethod::Sso),
            Ok(vec!["auth", "login", "--sso"])
        );
        assert_eq!(
            args(Agent::Claude, LoginAction::Logout, LoginMethod::Default),
            Ok(vec!["auth", "logout"])
        );
        assert_eq!(
            args(Agent::Codex, LoginAction::Login, LoginMethod::Default),
            Ok(vec!["login"])
        );
        assert_eq!(
            args(Agent::Codex, LoginAction::Login, LoginMethod::DeviceCode),
            Ok(vec!["login", "--device-auth"])
        );
        assert_eq!(
            args(Agent::Codex, LoginAction::Logout, LoginMethod::Default),
            Ok(vec!["logout"])
        );
        // A flag the agent does not have, or a method on sign-out, never reaches the CLI.
        for (agent, action, method) in [
            (Agent::Codex, LoginAction::Login, LoginMethod::Console),
            (Agent::Codex, LoginAction::Login, LoginMethod::Sso),
            (Agent::Claude, LoginAction::Login, LoginMethod::DeviceCode),
            (Agent::Claude, LoginAction::Logout, LoginMethod::Console),
            (Agent::Codex, LoginAction::Logout, LoginMethod::DeviceCode),
        ] {
            assert_eq!(
                args(agent, action, method),
                Err("account.method".to_string())
            );
        }
    }

    #[test]
    fn every_flag_is_in_the_real_help() {
        // Saved from `claude auth login --help` (2.1.346) and `codex login --help` (0.177.4).
        let claude = include_str!(
            "../../../../../docs/evidencias/auth-2026-12-13/claude-auth-login-help.txt"
        );
        let codex =
            include_str!("../../../../../docs/evidencias/auth-2026-12-13/codex-login-help.txt");
        for flag in ["--console", "--sso"] {
            assert!(claude.contains(flag), "{flag}");
        }
        assert!(codex.contains("--device-auth"));
    }
}
