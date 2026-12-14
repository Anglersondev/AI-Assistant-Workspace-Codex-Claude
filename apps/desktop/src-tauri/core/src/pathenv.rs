//! `PATH` for apps opened from Finder, the Dock or a desktop launcher.
//!
//! Such apps get a minimal `PATH` (`/usr/bin:/bin:/usr/sbin:/sbin` on macOS),
//! so `codex`, `claude`, `rtk` and `node` installed by npm, Homebrew or an
//! installer script are not found. The person's login shell knows the real
//! `PATH`, so it is asked once at start-up.
//!
//! This is the only place that starts a shell. The command text is a fixed
//! literal with no outside data in it (docs/decisoes.md, D-06).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::process::{self, Invocation};

const MARK: &str = "__AIW_PATH__";
const SCRIPT: &str = "printf '__AIW_PATH__%s__AIW_PATH__' \"$PATH\"";

/// Directories where the supported tools are commonly installed, added after
/// whatever the login shell reports, when they exist.
fn common_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
        home.join(".local/bin"),
        home.join(".npm-global/bin"),
        home.join(".cargo/bin"),
        home.join(".bun/bin"),
        home.join(".volta/bin"),
        home.join(".claude/local"),
    ];
    dirs.retain(|d| d.is_dir());
    dirs
}

/// Extracts the value between the markers; shells may print banners around it.
pub fn parse_marked(output: &str) -> Option<String> {
    let start = output.find(MARK)? + MARK.len();
    let end = output[start..].find(MARK)? + start;
    let value = &output[start..end];
    (!value.is_empty()).then(|| value.to_string())
}

/// Joins `PATH` entries, keeping the first occurrence of each.
pub fn merge(parts: impl IntoIterator<Item = PathBuf>) -> Option<OsString> {
    let mut seen: Vec<PathBuf> = Vec::new();
    for part in parts {
        if !part.as_os_str().is_empty() && !seen.contains(&part) {
            seen.push(part);
        }
    }
    std::env::join_paths(seen).ok()
}

/// The `PATH` the app should use: the login shell's, then the current one,
/// then common install folders. Returns `None` on Windows, where GUI apps
/// already receive the user's `PATH`.
pub fn resolve() -> Option<OsString> {
    if cfg!(windows) {
        return None;
    }
    let current = std::env::var_os("PATH").unwrap_or_default();
    let home = dirs::home_dir()?;
    let shell = std::env::var_os("SHELL")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .unwrap_or_else(|| {
            PathBuf::from(if cfg!(target_os = "macos") {
                "/bin/zsh"
            } else {
                "/bin/sh"
            })
        });
    let from_shell = process::run(
        &Invocation::new(&shell)
            .args(["-l", "-i", "-c", SCRIPT])
            .cwd(&home)
            .timeout(Duration::from_secs(5)),
    )
    .ok()
    .and_then(|out| parse_marked(&out.stdout));

    let mut parts: Vec<PathBuf> = Vec::new();
    if let Some(value) = from_shell {
        parts.extend(std::env::split_paths(&OsString::from(value)));
    }
    parts.extend(std::env::split_paths(&current));
    parts.extend(common_dirs(&home));
    merge(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_value_between_markers_despite_banners() {
        let noisy = "Welcome!\n__AIW_PATH__/opt/homebrew/bin:/usr/bin__AIW_PATH__\nbye";
        assert_eq!(
            parse_marked(noisy).as_deref(),
            Some("/opt/homebrew/bin:/usr/bin")
        );
        assert_eq!(parse_marked("no markers"), None);
        assert_eq!(parse_marked("__AIW_PATH____AIW_PATH__"), None);
    }

    #[test]
    fn merge_keeps_order_and_drops_repeats() {
        let merged = merge(["/a", "/b", "/a", "", "/c"].map(PathBuf::from)).unwrap();
        let back: Vec<_> = std::env::split_paths(&merged).collect();
        assert_eq!(back, ["/a", "/b", "/c"].map(PathBuf::from));
    }
}
