//! Sign-in state, read from each CLI's own status command. The app never
//! reads credential files.

use serde::{Deserialize, Serialize};

use crate::process::Output;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuthState {
    SignedIn,
    SignedOut,
    /// The command answered something this version of the app cannot read.
    Unknown,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AuthStatus {
    pub state: AuthState,
    /// How the CLI says it is signed in (for example `claude.ai`), when it says.
    pub method: Option<String>,
    /// The CLI's own first line, shown as is.
    pub detail: String,
}

/// `codex login status`: exit 0 when signed in, 1 with "Not logged in" when not
/// (observed on 0.177.4, `docs/evidencias/auth-2026-12-13`).
///
/// When signed in with an API key the line can carry part of the key, so a
/// signed-in answer keeps only the method and never the line itself.
pub fn from_codex_login_status(out: &Output) -> AuthStatus {
    let line = first_line(&out.stdout)
        .or_else(|| first_line(&out.stderr))
        .unwrap_or_default();
    let lower = line.to_ascii_lowercase();
    match out.code {
        Some(0) => AuthStatus {
            state: AuthState::SignedIn,
            method: if lower.contains("chatgpt") {
                Some("ChatGPT".into())
            } else if lower.contains("api key") {
                Some("API key".into())
            } else {
                None
            },
            detail: String::new(),
        },
        Some(1) if lower.contains("not logged in") => AuthStatus {
            state: AuthState::SignedOut,
            method: None,
            detail: line,
        },
        _ => AuthStatus {
            state: AuthState::Unknown,
            method: None,
            detail: line,
        },
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeAuth {
    logged_in: bool,
    #[serde(default)]
    auth_method: Option<String>,
}

/// `claude auth status --json`: `loggedIn` and `authMethod`. The exit code is 1
/// when signed out, so the JSON decides, not the code.
pub fn from_claude_auth_status(out: &Output) -> AuthStatus {
    match serde_json::from_str::<ClaudeAuth>(out.stdout.trim()) {
        Ok(auth) => AuthStatus {
            state: if auth.logged_in {
                AuthState::SignedIn
            } else {
                AuthState::SignedOut
            },
            method: auth.auth_method.filter(|m| m != "none" && !m.is_empty()),
            detail: String::new(),
        },
        Err(_) => AuthStatus {
            state: AuthState::Unknown,
            method: None,
            detail: first_line(&out.stderr)
                .or_else(|| first_line(&out.stdout))
                .unwrap_or_default(),
        },
    }
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(200).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(code: i32, stdout: &str, stderr: &str) -> Output {
        Output {
            code: Some(code),
            stdout: stdout.into(),
            stderr: stderr.into(),
            truncated: false,
        }
    }

    const CLAUDE_SIGNED_OUT: &str = include_str!(
        "../../../../../../docs/evidencias/auth-2026-12-13/claude-auth-status-signed-out.json"
    );

    #[test]
    fn codex_signed_out_as_observed() {
        let status = from_codex_login_status(&out(1, "Not logged in\n", ""));
        assert_eq!(status.state, AuthState::SignedOut);
        assert_eq!(status.detail, "Not logged in");
    }

    #[test]
    fn codex_exit_zero_is_signed_in() {
        let status = from_codex_login_status(&out(0, "Logged in using ChatGPT\n", ""));
        assert_eq!(status.state, AuthState::SignedIn);
        assert_eq!(status.method.as_deref(), Some("ChatGPT"));
    }

    #[test]
    fn codex_api_key_line_is_never_echoed() {
        let status = from_codex_login_status(&out(
            0,
            "Logged in using an API key - sk-proj-***abcd\n",
            "",
        ));
        assert_eq!(status.state, AuthState::SignedIn);
        assert_eq!(status.method.as_deref(), Some("API key"));
        assert!(status.detail.is_empty());
    }

    #[test]
    fn codex_other_answers_are_unknown() {
        assert_eq!(
            from_codex_login_status(&out(2, "", "error: unexpected argument")).state,
            AuthState::Unknown
        );
        assert_eq!(
            from_codex_login_status(&out(1, "network error", "")).state,
            AuthState::Unknown
        );
    }

    #[test]
    fn claude_signed_out_as_observed() {
        let status = from_claude_auth_status(&out(1, CLAUDE_SIGNED_OUT, ""));
        assert_eq!(status.state, AuthState::SignedOut);
        assert_eq!(status.method, None);
    }

    #[test]
    fn claude_signed_in_reports_the_method() {
        let status =
            from_claude_auth_status(&out(0, r#"{"loggedIn":true,"authMethod":"claude.ai"}"#, ""));
        assert_eq!(status.state, AuthState::SignedIn);
        assert_eq!(status.method.as_deref(), Some("claude.ai"));
    }

    #[test]
    fn claude_non_json_is_unknown_with_its_message() {
        let status = from_claude_auth_status(&out(1, "", "error: unknown option '--json'\n"));
        assert_eq!(status.state, AuthState::Unknown);
        assert_eq!(status.detail, "error: unknown option '--json'");
    }
}
