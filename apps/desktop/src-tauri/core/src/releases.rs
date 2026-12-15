//! Release versions read straight from each project's own Git repository.
//!
//! `git ls-remote --tags --refs <repo>` lists the published tags without an
//! account and without sending anything about the person or their projects.
//! No HTTP client is needed, and the answer is the repository itself, not a
//! mirror. Tags with a suffix (`-alpha.1`, `-rc.1`) are not releases.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;

use crate::process::{self, Invocation};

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
pub fn exact_version(text: &str) -> Option<Version> {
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

/// The first `X.Y.Z` word of a `--version` answer: `rtk 1.3.0`,
/// `codex-cli 0.177.4`, `2.1.347 (Claude Code)`.
pub fn parse_version(text: &str) -> Option<Version> {
    text.split_whitespace().find_map(exact_version)
}

/// The newest `<prefix>X.Y.Z` tag in `git ls-remote --tags --refs` output.
/// Codex tags its releases `rust-v0.177.4`; RTK and Claude Code `v1.3.0`.
pub fn latest_tag(ls_remote: &str, prefix: &str) -> Option<Version> {
    ls_remote
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter_map(|reference| reference.strip_prefix("refs/tags/"))
        .filter_map(|tag| tag.strip_prefix(prefix))
        .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        .filter_map(exact_version)
        .max()
}

/// A project whose releases the app can look up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub repo: &'static str,
    pub tag_prefix: &'static str,
}

/// Codex CLI: `openai/codex`, tags `rust-v0.177.4`.
pub const CODEX: Source = Source {
    repo: "https://github.com/openai/codex",
    tag_prefix: "rust-v",
};

/// Claude Code: `anthropics/claude-code`, tags `v2.1.347`.
pub const CLAUDE: Source = Source {
    repo: "https://github.com/anthropics/claude-code",
    tag_prefix: "v",
};

/// This app, under the repository name chosen for version 2 (D-14).
pub const APP: Source = Source {
    repo: "https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude",
    tag_prefix: "v",
};

impl Source {
    pub fn releases_url(&self) -> String {
        format!("{}/releases", self.repo)
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UpdateCheck {
    pub installed: Option<Version>,
    pub latest: Version,
    pub update_available: bool,
}

impl UpdateCheck {
    pub fn new(installed: Option<Version>, latest: Version) -> Self {
        Self {
            installed,
            latest,
            update_available: installed.is_some_and(|v| v < latest),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LookupError {
    #[error("could not read the releases: {0}")]
    Failed(String),
    #[error("the repository lists no release yet")]
    NoRelease,
    #[error("{0}")]
    Core(#[from] crate::CoreError),
}

const LS_REMOTE_TIMEOUT: Duration = Duration::from_secs(20);

/// The newest release of `source`, read with `git ls-remote`.
pub fn latest(git: &Path, source: Source) -> Result<Version, LookupError> {
    let out = process::run(
        &Invocation::new(git)
            .args(["ls-remote", "--tags", "--refs"])
            .arg(format!("{}.git", source.repo))
            // A repository that is missing or private answers with a login
            // request; never wait for someone to type a password.
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GCM_INTERACTIVE", "never")
            .timeout(LS_REMOTE_TIMEOUT),
    )?;
    if !out.success() {
        let detail = out
            .stderr
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim();
        return Err(LookupError::Failed(detail.to_string()));
    }
    latest_tag(&out.stdout, source.tag_prefix).ok_or(LookupError::NoRelease)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    #[test]
    fn versions_from_each_tool() {
        assert_eq!(parse_version("rtk 1.3.0"), Some(v(1, 3, 0)));
        assert_eq!(parse_version("codex-cli 0.177.4\n"), Some(v(0, 177, 4)));
        assert_eq!(parse_version("2.1.347 (Claude Code)"), Some(v(2, 1, 347)));
        assert_eq!(parse_version("rtk"), None);
        assert_eq!(parse_version("rtk 1.3"), None);
        assert_eq!(parse_version("tool 1.2.3-beta"), None);
    }

    #[test]
    fn the_newest_release_is_picked_by_number_not_by_text() {
        let ls = "a\trefs/tags/v2.1.9\nb\trefs/tags/v2.1.10\nc\trefs/tags/v2.1.11-rc.1\nd\trefs/tags/latest\n";
        assert_eq!(latest_tag(ls, "v"), Some(v(2, 1, 10)));
        assert_eq!(latest_tag("", "v"), None);
    }

    #[test]
    fn codex_tags_need_their_prefix() {
        // Lines as `git ls-remote` printed them for openai/codex on 14/12/2026.
        let ls = "1\trefs/tags/rust-v0.177.4\n\
                  2\trefs/tags/rust-v0.178.0-alpha.1\n\
                  3\trefs/tags/rust-vv0.99.0-alpha.8\n\
                  4\trefs/tags/rust-v.0.0.2504291921\n\
                  5\trefs/tags/winget-test-rust-v0.106.0-alpha.9\n\
                  6\trefs/tags/v9.9.9\n";
        assert_eq!(latest_tag(ls, "rust-v"), Some(v(0, 177, 4)));
    }

    #[test]
    fn an_update_needs_a_known_older_version() {
        assert!(UpdateCheck::new(Some(v(1, 2, 0)), v(1, 3, 0)).update_available);
        assert!(!UpdateCheck::new(Some(v(1, 3, 0)), v(1, 3, 0)).update_available);
        assert!(!UpdateCheck::new(Some(v(1, 4, 0)), v(1, 3, 0)).update_available);
        assert!(!UpdateCheck::new(None, v(1, 3, 0)).update_available);
    }
}
