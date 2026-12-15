//! Worktrees for parallel sessions (D-09): each agent works on its own copy
//! of the repository, in a sibling folder `<repo>-<agent>-<task>` on a new
//! branch `aiw/<agent>-<task>`. Version 1 used `assistente/…`; those are
//! listed and managed the same way.
//!
//! The app never merges, never uses `--force`, and only removes a worktree it
//! created that has no changed or untracked file. Ignored files (dependencies,
//! build output, a local `.env`) would be deleted by `git worktree remove`, so
//! they are listed and a removal goes ahead only when the caller confirms
//! them by name. The branch is always kept.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

use crate::agents::Agent;
use crate::error::{CoreError, Result};
use crate::git::{self, call, checked};

pub const PREFIX: &str = "aiw/";
/// Ignored entries named in the list; a folder with more is removed by hand.
const IGNORED_LISTED: usize = 20;
pub const V1_PREFIX: &str = "assistente/";
const CREATE_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Clean,
    Dirty,
    Missing,
    Unknown,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Worktree {
    pub path: PathBuf,
    pub branch: Option<String>,
    pub head: Option<String>,
    /// The repository's main folder.
    pub main: bool,
    /// Created by the app (or by version 1).
    pub managed: bool,
    pub agent: Option<Agent>,
    pub task: Option<String>,
    pub state: State,
    /// Changed or untracked files.
    pub changes: u32,
    /// Ignored files that a removal would delete.
    pub ignored: u32,
    /// The first of them, as `git status` names them (a folder ends in `/`).
    pub ignored_names: Vec<String>,
    pub locked: bool,
    pub prunable: bool,
}

/// `task` as a branch and folder suffix: up to 40 lower-case letters,
/// digits or dashes, starting with a letter or digit (version 1's rule).
pub fn valid_task(task: &str) -> bool {
    let b = task.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && b[0].is_ascii_alphanumeric()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

fn agent_of(branch: &str) -> Option<(Agent, String)> {
    let rest = branch
        .strip_prefix(PREFIX)
        .or_else(|| branch.strip_prefix(V1_PREFIX))?;
    let (agent, task) = rest.split_once('-')?;
    let agent = match agent {
        "codex" => Agent::Codex,
        "claude" => Agent::Claude,
        _ => return None,
    };
    valid_task(task).then(|| (agent, task.to_string()))
}

/// Parses `git worktree list --porcelain -z`.
pub fn parse_list(text: &str) -> Vec<Worktree> {
    let mut out = Vec::new();
    for record in text.split("\0\0") {
        let fields: Vec<&str> = record.split('\0').filter(|f| !f.is_empty()).collect();
        let Some(path) = fields.first().and_then(|f| f.strip_prefix("worktree ")) else {
            continue;
        };
        let branch = fields
            .iter()
            .find_map(|f| f.strip_prefix("branch refs/heads/"))
            .map(str::to_string);
        let parsed = branch.as_deref().and_then(agent_of);
        out.push(Worktree {
            path: PathBuf::from(path),
            // All zeros: a branch with no commit yet.
            head: fields
                .iter()
                .find_map(|f| f.strip_prefix("HEAD "))
                .filter(|h| h.bytes().any(|b| b != b'0'))
                .map(str::to_string),
            main: out.is_empty(),
            managed: parsed.is_some(),
            agent: parsed.as_ref().map(|p| p.0),
            task: parsed.map(|p| p.1),
            branch,
            state: State::Unknown,
            changes: 0,
            ignored: 0,
            ignored_names: Vec::new(),
            locked: fields
                .iter()
                .any(|f| *f == "locked" || f.starts_with("locked ")),
            prunable: fields
                .iter()
                .any(|f| *f == "prunable" || f.starts_with("prunable ")),
        });
    }
    out
}

fn inspect(program: &Path, worktree: &mut Worktree) {
    if !worktree.path.is_dir() {
        worktree.state = State::Missing;
        return;
    }
    let out = git::run(&call(program, &worktree.path).args([
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
        "--ignored=matching",
        "--ignore-submodules=none",
    ]));
    let Some(out) = out.ok().filter(|o| o.success()) else {
        worktree.state = State::Unknown;
        return;
    };
    let mut records = out.stdout.split('\0').filter(|r| r.len() > 3);
    while let Some(record) = records.next() {
        if let Some(name) = record.strip_prefix("!! ") {
            worktree.ignored += 1;
            if worktree.ignored_names.len() < IGNORED_LISTED {
                worktree.ignored_names.push(name.to_string());
            }
        } else {
            worktree.changes += 1;
            // A rename record is followed by its old path.
            if record.starts_with('R') || record.starts_with('C') {
                let _ = records.next();
            }
        }
    }
    worktree.state = if worktree.changes == 0 {
        State::Clean
    } else {
        State::Dirty
    };
}

pub fn list(program: &Path, repo: &Path) -> Result<Vec<Worktree>> {
    let out = checked(&call(program, repo).args(["worktree", "list", "--porcelain", "-z"]))?;
    let mut items = parse_list(&out.stdout);
    for item in items.iter_mut() {
        inspect(program, item);
    }
    Ok(items)
}

fn same(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// Folder and branch a new worktree would get.
pub fn names(repo: &Path, agent: Agent, task: &str) -> Result<(PathBuf, String)> {
    if !valid_task(task) {
        return Err(CoreError::rule("worktree.invalid_task", task));
    }
    let name = repo
        .file_name()
        .ok_or_else(|| CoreError::NoParent(repo.display().to_string()))?
        .to_string_lossy()
        .into_owned();
    let parent = repo
        .parent()
        .ok_or_else(|| CoreError::NoParent(repo.display().to_string()))?;
    let suffix = format!("{}-{task}", agent.program_name());
    Ok((
        parent.join(format!("{name}-{suffix}")),
        format!("{PREFIX}{suffix}"),
    ))
}

/// Creates the worktree from the current commit of `repo`, which must be
/// the top folder of a repository with at least one commit.
pub fn create(program: &Path, repo: &Path, agent: Agent, task: &str) -> Result<Worktree> {
    let repo = fs::canonicalize(repo)?;
    let top = git::root(program, &repo)?
        .filter(|path| same(path, &repo))
        .ok_or_else(|| CoreError::rule("worktree.need_repo", repo.display().to_string()))?;
    let head = git::run(&call(program, &repo).args([
        "rev-parse",
        "--verify",
        "--quiet",
        "HEAD^{commit}",
    ]))?;
    if !head.success() {
        return Err(CoreError::rule(
            "worktree.need_commit",
            repo.display().to_string(),
        ));
    }
    // Use Git's path spelling for the worktree argument. On Windows Rust's
    // canonical path can start with a verbatim prefix Git cannot use here.
    let (target, branch) = names(&top, agent, task)?;
    let branch_exists = git::run(&call(program, &repo).args([
        "show-ref",
        "--verify",
        "--quiet",
        &format!("refs/heads/{branch}"),
    ]))?
    .success();
    if fs::symlink_metadata(&target).is_ok() || branch_exists {
        return Err(CoreError::rule(
            "worktree.exists",
            target.display().to_string(),
        ));
    }
    // Reserving the folder stops Git from adopting one created meanwhile.
    fs::create_dir(&target)?;
    let added = checked(
        &call(program, &repo)
            .args(["worktree", "add", "-b", &branch])
            .arg(&target)
            .arg("HEAD")
            .timeout(CREATE_TIMEOUT),
    );
    if let Err(error) = added {
        // Removes the reservation only while it is still empty.
        let _ = fs::remove_dir(&target);
        return Err(error);
    }
    let mut items = list(program, &repo)?;
    let index = items
        .iter()
        .position(|w| same(&w.path, &target))
        .ok_or_else(|| CoreError::rule("worktree.not_found", target.display().to_string()))?;
    Ok(items.swap_remove(index))
}

/// Removes a worktree the app created, only when its folder is clean. The
/// branch stays; nothing is forced.
/// Removes a clean worktree the app created. `confirmed_ignored` must name
/// every ignored entry the folder holds now, as the confirmation showed
/// them; anything else (more files ignored since) refuses the removal.
pub fn remove(
    program: &Path,
    repo: &Path,
    path: &Path,
    confirmed_ignored: &[String],
) -> Result<()> {
    let items = list(program, repo)?;
    let item = items
        .iter()
        .find(|w| same(&w.path, path) || w.path == path)
        .ok_or_else(|| CoreError::rule("worktree.not_found", path.display().to_string()))?;
    if item.main || !item.managed {
        return Err(CoreError::rule(
            "worktree.not_managed",
            path.display().to_string(),
        ));
    }
    if item.locked {
        return Err(CoreError::rule(
            "worktree.locked",
            path.display().to_string(),
        ));
    }
    if item.state != State::Clean {
        return Err(CoreError::rule(
            "worktree.not_clean",
            path.display().to_string(),
        ));
    }
    let listed_all = item.ignored as usize == item.ignored_names.len();
    if item.ignored > 0 && (!listed_all || item.ignored_names.as_slice() != confirmed_ignored) {
        return Err(CoreError::rule(
            "worktree.has_ignored",
            item.ignored_names.join(", "),
        ));
    }
    checked(
        &call(program, repo)
            .args(["worktree", "remove"])
            .arg(&item.path),
    )?;
    Ok(())
}

fn prune_output(out: &crate::process::Output) -> String {
    format!("{}{}", out.stdout, out.stderr).trim().to_string()
}

/// What `git worktree prune` would clean: records of folders that no longer
/// exist. No file or branch is touched.
pub fn prune_preview(program: &Path, repo: &Path) -> Result<String> {
    let out = checked(&call(program, repo).args(["worktree", "prune", "--dry-run", "--verbose"]))?;
    Ok(prune_output(&out))
}

pub fn prune(program: &Path, repo: &Path) -> Result<String> {
    let out = checked(&call(program, repo).args(["worktree", "prune", "--verbose"]))?;
    Ok(prune_output(&out))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FileStat {
    pub path: String,
    /// `None` for binary files.
    pub added: Option<u32>,
    pub removed: Option<u32>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Comparison {
    pub base: String,
    pub other: String,
    pub files: Vec<FileStat>,
    pub patch: String,
    pub truncated: bool,
}

/// What `other` changed since it left `base` (`git diff base...other`).
/// Only local branch names are accepted.
pub fn compare(program: &Path, repo: &Path, base: &str, other: &str) -> Result<Comparison> {
    let known = git::branches(program, repo)?;
    for name in [base, other] {
        if !known.iter().any(|b| b.name == name) {
            return Err(CoreError::rule("worktree.unknown_branch", name));
        }
    }
    let range = format!("refs/heads/{base}...refs/heads/{other}");
    let stat = checked(&call(program, repo).args([
        "diff",
        "--numstat",
        "-z",
        "--no-renames",
        &range,
        "--",
    ]))?;
    let files = stat
        .stdout
        .split('\0')
        .filter(|r| !r.is_empty())
        .filter_map(|record| {
            let mut parts = record.splitn(3, '\t');
            let added = parts.next()?;
            let removed = parts.next()?;
            Some(FileStat {
                added: added.parse().ok(),
                removed: removed.parse().ok(),
                path: parts.next()?.to_string(),
            })
        })
        .collect();
    let patch =
        checked(&call(program, repo).args(["diff", "--no-color", "--no-ext-diff", &range, "--"]))?;
    Ok(Comparison {
        base: base.into(),
        other: other.into(),
        files,
        truncated: patch.truncated,
        patch: patch.stdout,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_list_is_read_and_branches_tell_the_agent() {
        let text = "worktree /r/app\0HEAD aaa\0branch refs/heads/main\0\0\
worktree /r/app-codex-login\0HEAD bbb\0branch refs/heads/aiw/codex-login\0\0\
worktree /r/app-claude-old\0HEAD ccc\0branch refs/heads/assistente/claude-old\0locked\0\0\
worktree /r/gone\0HEAD ddd\0detached\0prunable gitdir file points to non-existent location\0\0";
        let items = parse_list(text);
        assert_eq!(items.len(), 4);
        assert!(items[0].main && !items[0].managed);
        assert_eq!(items[1].agent, Some(Agent::Codex));
        assert_eq!(items[1].task.as_deref(), Some("login"));
        assert_eq!(items[2].agent, Some(Agent::Claude));
        assert!(items[2].locked);
        assert!(items[3].prunable && items[3].branch.is_none());
        assert_eq!(items[0].head.as_deref(), Some("aaa"));
        let unborn = parse_list(&format!(
            "worktree /r/new\0HEAD {}\0branch refs/heads/main\0\0",
            "0".repeat(40)
        ));
        assert_eq!(unborn[0].head, None, "no commit yet");
    }

    #[test]
    fn task_names_follow_version_1() {
        assert!(valid_task("login-2"));
        for bad in ["", "-x", "Login", "a b", "a/b", &"x".repeat(41)] {
            assert!(!valid_task(bad), "{bad}");
        }
        assert_eq!(agent_of("aiw/gemini-x"), None);
    }
}
