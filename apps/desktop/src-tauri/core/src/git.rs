//! Read-only views of a Git repository: status, changes, history, branches.
//! The app never commits, merges, pushes or rewrites anything here; the only
//! commands that change a repository live in `worktrees`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

use crate::error::{CoreError, Result};
use crate::process::{self, Invocation, Output};

const TIMEOUT: Duration = Duration::from_secs(20);
pub const MAX_STATUS_FILES: usize = 500;

/// A git call that never asks for a password, never takes optional locks and
/// ignores `GIT_DIR`/`GIT_WORK_TREE` inherited from the app's environment.
pub fn call(program: &Path, cwd: &Path) -> Invocation {
    Invocation::new(program)
        .cwd(cwd)
        .timeout(TIMEOUT)
        .args(["--no-optional-locks", "-c", "core.quotePath=false"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
}

pub fn run(invocation: &Invocation) -> Result<Output> {
    process::run(invocation)
}

pub fn checked(invocation: &Invocation) -> Result<Output> {
    let out = process::run(invocation)?;
    if out.success() {
        Ok(out)
    } else {
        Err(CoreError::Tool {
            program: "git".into(),
            detail: error_detail(&out),
        })
    }
}

fn error_detail(out: &Output) -> String {
    let stderr = out.stderr.trim();
    let text = if stderr.is_empty() {
        out.stdout.trim()
    } else {
        stderr
    };
    text.chars().take(800).collect()
}

pub fn first_line(out: &Output) -> String {
    out.stderr
        .lines()
        .chain(out.stdout.lines())
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .chars()
        .take(300)
        .collect()
}

/// The repository's top folder, or `None` when `folder` is not inside one.
pub fn root(program: &Path, folder: &Path) -> Result<Option<PathBuf>> {
    let out = run(&call(program, folder).args(["rev-parse", "--show-toplevel"]))?;
    if !out.success() {
        return Ok(None);
    }
    let line = out.stdout.trim_end_matches(['\r', '\n']);
    Ok((!line.is_empty()).then(|| PathBuf::from(line)))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Index (staged) and worktree letters of `git status`, `.` for none.
    pub staged: char,
    pub unstaged: char,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Changed,
    Renamed,
    Conflict,
    Untracked,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Status {
    pub root: PathBuf,
    /// `None` when HEAD is detached.
    pub branch: Option<String>,
    /// `None` before the first commit.
    pub head: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub changes: Vec<Change>,
    pub truncated: bool,
}

/// Parses `git status --porcelain=v2 --branch -z`.
pub fn parse_status(text: &str) -> Status {
    let mut status = Status::default();
    let mut fields = text.split('\0');
    while let Some(record) = fields.next() {
        if record.is_empty() {
            continue;
        }
        if let Some(rest) = record.strip_prefix("# ") {
            let (key, value) = rest.split_once(' ').unwrap_or((rest, ""));
            match key {
                "branch.oid" if value != "(initial)" => status.head = Some(value.to_string()),
                "branch.head" if value != "(detached)" => status.branch = Some(value.to_string()),
                "branch.upstream" => status.upstream = Some(value.to_string()),
                "branch.ab" => {
                    for part in value.split_whitespace() {
                        if let Some(n) = part.strip_prefix('+') {
                            status.ahead = n.parse().unwrap_or(0);
                        } else if let Some(n) = part.strip_prefix('-') {
                            status.behind = n.parse().unwrap_or(0);
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        let kind = record.as_bytes()[0];
        let change = match kind {
            b'1' | b'2' | b'u' => {
                let skip = match kind {
                    b'1' => 8,
                    b'2' => 9,
                    _ => 10,
                };
                let mut parts = record.splitn(skip + 1, ' ');
                let _ = parts.next();
                let xy: Vec<char> = parts.next().unwrap_or("..").chars().collect();
                let path = parts.nth(skip - 2).unwrap_or("").to_string();
                let from = if kind == b'2' {
                    fields.next().map(str::to_string)
                } else {
                    None
                };
                Change {
                    path,
                    from,
                    staged: xy.first().copied().unwrap_or('.'),
                    unstaged: xy.get(1).copied().unwrap_or('.'),
                    kind: match kind {
                        b'2' => ChangeKind::Renamed,
                        b'u' => ChangeKind::Conflict,
                        _ => ChangeKind::Changed,
                    },
                }
            }
            b'?' => Change {
                path: record[2..].to_string(),
                from: None,
                staged: '.',
                unstaged: '?',
                kind: ChangeKind::Untracked,
            },
            _ => continue,
        };
        if status.changes.len() < MAX_STATUS_FILES {
            status.changes.push(change);
        } else {
            status.truncated = true;
        }
    }
    status
}

pub fn status(program: &Path, folder: &Path) -> Result<Option<Status>> {
    let Some(root) = root(program, folder)? else {
        return Ok(None);
    };
    let out = checked(&call(program, &root).args([
        "status",
        "--porcelain=v2",
        "--branch",
        "-z",
        "--untracked-files=all",
    ]))?;
    let mut status = parse_status(&out.stdout);
    status.root = root;
    Ok(Some(status))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Commit {
    pub id: String,
    pub short: String,
    pub author: String,
    /// Seconds since 1970.
    pub date: i64,
    pub subject: String,
}

pub fn log(program: &Path, folder: &Path, limit: u32) -> Result<Vec<Commit>> {
    let out = run(&call(program, folder).args([
        "log".to_string(),
        format!("--max-count={}", limit.clamp(1, 500)),
        "--format=%H%x1f%h%x1f%an%x1f%at%x1f%s%x1e".to_string(),
    ]))?;
    if !out.success() {
        // A repository without commits has no history yet.
        return Ok(Vec::new());
    }
    Ok(out
        .stdout
        .split('\u{1e}')
        .filter_map(|record| {
            let mut f = record.trim_start_matches('\n').split('\u{1f}');
            Some(Commit {
                id: f.next().filter(|s| !s.is_empty())?.to_string(),
                short: f.next()?.to_string(),
                author: f.next()?.to_string(),
                date: f.next()?.parse().unwrap_or(0),
                subject: f.next().unwrap_or("").to_string(),
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Branch {
    pub name: String,
    pub current: bool,
    pub upstream: Option<String>,
    pub date: i64,
    pub subject: String,
}

pub fn branches(program: &Path, folder: &Path) -> Result<Vec<Branch>> {
    let out = checked(&call(program, folder).args([
        "for-each-ref",
        "--sort=-committerdate",
        "--format=%(refname:short)%1f%(HEAD)%1f%(upstream:short)%1f%(committerdate:unix)%1f%(contents:subject)",
        "refs/heads",
    ]))?;
    Ok(out
        .stdout
        .lines()
        .filter_map(|line| {
            let mut f = line.split('\u{1f}');
            let name = f.next().filter(|s| !s.is_empty())?.to_string();
            Some(Branch {
                name,
                current: f.next() == Some("*"),
                upstream: f.next().filter(|s| !s.is_empty()).map(str::to_string),
                date: f.next().and_then(|d| d.parse().ok()).unwrap_or(0),
                subject: f.next().unwrap_or("").to_string(),
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Diff {
    pub text: String,
    pub truncated: bool,
}

fn relative_ok(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('-')
        && !path.starts_with('/')
        && !path.split(['/', '\\']).any(|p| p == "..")
}

/// The change of one file, staged or not, as a patch.
pub fn diff_file(program: &Path, folder: &Path, path: &str, staged: bool) -> Result<Diff> {
    if !relative_ok(path) {
        return Err(CoreError::rule("git.invalid_path", path));
    }
    let mut args = vec!["diff", "--no-color", "--no-ext-diff"];
    if staged {
        args.push("--cached");
    }
    args.extend(["--", path]);
    let out = checked(&call(program, folder).args(args))?;
    Ok(Diff {
        text: out.stdout,
        truncated: out.truncated,
    })
}

/// A commit's message and patch.
pub fn show(program: &Path, folder: &Path, id: &str) -> Result<Diff> {
    if id.len() < 4 || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(CoreError::rule("git.invalid_commit", id));
    }
    let out = checked(&call(program, folder).args([
        "show",
        "--no-color",
        "--no-ext-diff",
        "--stat",
        "--patch",
        id,
        "--",
    ]))?;
    Ok(Diff {
        text: out.stdout,
        truncated: out.truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_v2_is_read() {
        let text = "# branch.oid 1234abcd\0# branch.head main\0# branch.upstream origin/main\0# branch.ab +2 -1\0\
1 .M N... 100644 100644 100644 aaa bbb src/a b.rs\0\
2 R. N... 100644 100644 100644 aaa bbb R100 new.rs\0old.rs\0\
u UU N... 100644 100644 100644 100644 aaa bbb ccc both.rs\0\
? notes/novo arquivo.md\0";
        let s = parse_status(text);
        assert_eq!(s.branch.as_deref(), Some("main"));
        assert_eq!(s.head.as_deref(), Some("1234abcd"));
        assert_eq!((s.ahead, s.behind), (2, 1));
        assert_eq!(s.changes.len(), 4);
        assert_eq!(s.changes[0].path, "src/a b.rs");
        assert_eq!((s.changes[0].staged, s.changes[0].unstaged), ('.', 'M'));
        assert_eq!(s.changes[1].path, "new.rs");
        assert_eq!(s.changes[1].from.as_deref(), Some("old.rs"));
        assert_eq!(s.changes[2].kind, ChangeKind::Conflict);
        assert_eq!(s.changes[2].path, "both.rs");
        assert_eq!(s.changes[3].path, "notes/novo arquivo.md");
        assert_eq!(s.changes[3].kind, ChangeKind::Untracked);
    }

    #[test]
    fn detached_and_initial_heads() {
        let s = parse_status("# branch.oid (initial)\0# branch.head (detached)\0");
        assert_eq!(s.head, None);
        assert_eq!(s.branch, None);
    }

    #[test]
    fn paths_cannot_become_options() {
        assert!(relative_ok("src/main.rs"));
        for bad in ["", "-p", "/etc/passwd", "../x", "a/../../b"] {
            assert!(!relative_ok(bad), "{bad}");
        }
    }
}
