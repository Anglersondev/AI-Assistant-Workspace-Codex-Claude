//! Git views and worktrees against real repositories in temporary folders.
//! Skipped when Git is not installed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use aiw_core::agents::Agent;
use aiw_core::git::{self, ChangeKind};
use aiw_core::worktrees::{self, State};

fn git_program() -> Option<PathBuf> {
    which::which("git").ok()
}

/// Runs git for the test's own setup, with a fixed identity and none of the
/// person's settings.
fn sh(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn repo() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("app");
    fs::create_dir(&root).unwrap();
    sh(&root, &["init", "--quiet"]);
    fs::write(root.join("a.txt"), "one\n").unwrap();
    fs::write(root.join(".gitignore"), "target/\n").unwrap();
    sh(&root, &["add", "."]);
    sh(&root, &["commit", "--quiet", "-m", "Primeiro commit"]);
    let root = fs::canonicalize(root).unwrap();
    (dir, root)
}

#[test]
fn status_log_branches_and_diffs_are_read_only_views() {
    let Some(program) = git_program() else { return };
    let (_dir, root) = repo();
    fs::write(root.join("a.txt"), "two\n").unwrap();
    fs::write(root.join("novo arquivo.md"), "x\n").unwrap();
    sh(&root, &["mv", ".gitignore", "ignore.txt"]);

    let status = git::status(&program, &root.join("."))
        .unwrap()
        .expect("a repository");
    assert_eq!(status.branch.as_deref(), Some("main"));
    assert!(status.head.is_some());
    let kinds: Vec<(&str, ChangeKind)> = status
        .changes
        .iter()
        .map(|c| (c.path.as_str(), c.kind))
        .collect();
    assert!(kinds.contains(&("a.txt", ChangeKind::Changed)));
    assert!(kinds.contains(&("novo arquivo.md", ChangeKind::Untracked)));
    assert!(kinds.contains(&("ignore.txt", ChangeKind::Renamed)));

    let log = git::log(&program, &root, 10).unwrap();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].subject, "Primeiro commit");
    let branches = git::branches(&program, &root).unwrap();
    assert_eq!(branches.len(), 1);
    assert!(branches[0].current);
    let diff = git::diff_file(&program, &root, "a.txt", false).unwrap();
    assert!(diff.text.contains("-one\n+two"));
    let shown = git::show(&program, &root, &log[0].id).unwrap();
    assert!(shown.text.contains("Primeiro commit"));
    assert!(git::show(&program, &root, "--output=/tmp/x").is_err());
    assert!(git::diff_file(&program, &root, "--output=/tmp/x", false).is_err());

    let outside = tempfile::tempdir().unwrap();
    assert!(git::status(&program, outside.path()).unwrap().is_none());
}

#[test]
fn worktrees_are_created_compared_and_removed_only_when_clean() {
    let Some(program) = git_program() else { return };
    let (dir, root) = repo();

    let created = worktrees::create(&program, &root, Agent::Codex, "login").unwrap();
    let expected = fs::canonicalize(dir.path())
        .unwrap()
        .join("app-codex-login");
    assert_eq!(fs::canonicalize(&created.path).unwrap(), expected);
    assert_eq!(created.branch.as_deref(), Some("aiw/codex-login"));
    assert_eq!(created.agent, Some(Agent::Codex));
    assert_eq!(created.state, State::Clean);
    assert_eq!(
        worktrees::create(&program, &root, Agent::Codex, "login")
            .unwrap_err()
            .code(),
        "worktree.exists"
    );
    assert_eq!(
        worktrees::create(&program, &root, Agent::Codex, "Login!")
            .unwrap_err()
            .code(),
        "worktree.invalid_task"
    );

    // A change blocks removal.
    fs::write(expected.join("b.txt"), "novo\n").unwrap();
    let listed = worktrees::list(&program, &root).unwrap();
    let item = listed.iter().find(|w| w.managed).unwrap();
    assert_eq!((item.state, item.changes), (State::Dirty, 1));
    assert_eq!(
        worktrees::remove(&program, &root, &expected, &[])
            .unwrap_err()
            .code(),
        "worktree.not_clean"
    );

    // Committed work is compared with the base branch, read-only.
    sh(&expected, &["add", "b.txt"]);
    sh(&expected, &["commit", "--quiet", "-m", "Adiciona b"]);
    let comparison = worktrees::compare(&program, &root, "main", "aiw/codex-login").unwrap();
    assert_eq!(comparison.files.len(), 1);
    assert_eq!(comparison.files[0].path, "b.txt");
    assert_eq!(comparison.files[0].added, Some(1));
    assert!(comparison.patch.contains("+novo"));
    assert_eq!(
        worktrees::compare(&program, &root, "main", "--output=x")
            .unwrap_err()
            .code(),
        "worktree.unknown_branch"
    );

    // Ignored files would be deleted by a removal: they are listed, and the
    // removal goes ahead only when the confirmation named exactly them.
    fs::create_dir(expected.join("target")).unwrap();
    fs::write(expected.join("target/out.bin"), "x").unwrap();
    let listed = worktrees::list(&program, &root).unwrap();
    let item = listed.iter().find(|w| w.managed).unwrap();
    assert_eq!(item.state, State::Clean);
    assert_eq!(
        (item.ignored, item.ignored_names.clone()),
        (1, vec!["target/".to_string()])
    );
    let refused = worktrees::remove(&program, &root, &expected, &[]).unwrap_err();
    assert_eq!(refused.code(), "worktree.has_ignored");
    assert!(refused.to_string().contains("target/"));
    // Something ignored after the confirmation was shown is not covered by it.
    fs::write(root.join(".git/info/exclude"), ".env\n").unwrap();
    fs::write(expected.join(".env"), "SEGREDO=1\n").unwrap();
    assert_eq!(
        worktrees::remove(&program, &root, &expected, &["target/".to_string()])
            .unwrap_err()
            .code(),
        "worktree.has_ignored"
    );
    assert!(expected.join(".env").exists());
    let confirmed = worktrees::list(&program, &root)
        .unwrap()
        .into_iter()
        .find(|w| w.managed)
        .unwrap()
        .ignored_names;
    assert_eq!(confirmed, [".env", "target/"]);

    worktrees::remove(&program, &root, &expected, &confirmed).unwrap();
    assert!(!expected.exists());
    // The branch and its commit are kept.
    let branches = git::branches(&program, &root).unwrap();
    assert!(branches.iter().any(|b| b.name == "aiw/codex-login"));

    // The main folder is never removed.
    assert_eq!(
        worktrees::remove(&program, &root, &root, &[])
            .unwrap_err()
            .code(),
        "worktree.not_managed"
    );
}

#[test]
fn prune_only_forgets_records_of_missing_folders() {
    let Some(program) = git_program() else { return };
    let (_dir, root) = repo();
    let created = worktrees::create(&program, &root, Agent::Claude, "docs").unwrap();
    fs::remove_dir_all(&created.path).unwrap();
    let listed = worktrees::list(&program, &root).unwrap();
    assert_eq!(
        listed.iter().find(|w| w.managed).unwrap().state,
        State::Missing
    );
    let preview = worktrees::prune_preview(&program, &root).unwrap();
    assert!(preview.contains("docs"), "{preview}");
    assert_eq!(
        worktrees::list(&program, &root).unwrap().len(),
        2,
        "dry run changed nothing"
    );
    worktrees::prune(&program, &root).unwrap();
    assert_eq!(worktrees::list(&program, &root).unwrap().len(), 1);
    assert!(
        git::branches(&program, &root)
            .unwrap()
            .iter()
            .any(|b| b.name == "aiw/claude-docs")
    );
}

#[test]
fn a_repository_needs_a_commit_and_its_top_folder() {
    let Some(program) = git_program() else { return };
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("vazio");
    fs::create_dir(&empty).unwrap();
    sh(&empty, &["init", "--quiet"]);
    assert_eq!(
        worktrees::create(&program, &empty, Agent::Codex, "x")
            .unwrap_err()
            .code(),
        "worktree.need_commit"
    );
    let (_dir2, root) = repo();
    fs::create_dir(root.join("sub")).unwrap();
    assert_eq!(
        worktrees::create(&program, &root.join("sub"), Agent::Codex, "x")
            .unwrap_err()
            .code(),
        "worktree.need_repo"
    );
}
