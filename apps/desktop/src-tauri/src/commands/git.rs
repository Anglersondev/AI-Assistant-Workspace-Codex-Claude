//! Read-only Git views and the worktrees of parallel sessions. Nothing here
//! commits, merges or pushes.

use std::path::PathBuf;

use aiw_core::agents::Agent;
use aiw_core::git::{self, Branch, Commit, Diff, Status};
use aiw_core::tools::{self, Tool};
use aiw_core::worktrees::{self, Comparison, Worktree};
use serde::Serialize;

use super::CommandError;

fn git_program() -> Result<PathBuf, CommandError> {
    tools::locate(Tool::Git).ok_or(CommandError {
        code: "git.missing".into(),
        detail: "git was not found".into(),
    })
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce(PathBuf) -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(move || work(git_program()?)).await?
}

#[tauri::command]
pub async fn git_status(path: PathBuf) -> Result<Option<Status>, CommandError> {
    blocking(move |g| Ok(git::status(&g, &path)?)).await
}

#[tauri::command]
pub async fn git_log(path: PathBuf, limit: u32) -> Result<Vec<Commit>, CommandError> {
    blocking(move |g| Ok(git::log(&g, &path, limit)?)).await
}

#[tauri::command]
pub async fn git_branches(path: PathBuf) -> Result<Vec<Branch>, CommandError> {
    blocking(move |g| Ok(git::branches(&g, &path)?)).await
}

#[tauri::command]
pub async fn git_diff(path: PathBuf, file: String, staged: bool) -> Result<Diff, CommandError> {
    blocking(move |g| Ok(git::diff_file(&g, &path, &file, staged)?)).await
}

#[tauri::command]
pub async fn git_show(path: PathBuf, id: String) -> Result<Diff, CommandError> {
    blocking(move |g| Ok(git::show(&g, &path, &id)?)).await
}

#[tauri::command]
pub async fn worktrees_list(repo: PathBuf) -> Result<Vec<Worktree>, CommandError> {
    blocking(move |g| Ok(worktrees::list(&g, &repo)?)).await
}

#[derive(Serialize)]
pub struct WorktreeNames {
    pub path: PathBuf,
    pub branch: String,
}

#[tauri::command]
pub async fn worktree_names(
    repo: PathBuf,
    agent: Agent,
    task: String,
) -> Result<WorktreeNames, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let (path, branch) = worktrees::names(&repo, agent, &task)?;
        Ok(WorktreeNames { path, branch })
    })
    .await?
}

#[tauri::command]
pub async fn worktree_create(
    repo: PathBuf,
    agent: Agent,
    task: String,
) -> Result<Worktree, CommandError> {
    blocking(move |g| Ok(worktrees::create(&g, &repo, agent, &task)?)).await
}

#[tauri::command]
pub async fn worktree_remove(
    repo: PathBuf,
    path: PathBuf,
    confirmed_ignored: Vec<String>,
) -> Result<(), CommandError> {
    blocking(move |g| Ok(worktrees::remove(&g, &repo, &path, &confirmed_ignored)?)).await
}

#[tauri::command]
pub async fn worktrees_prune_preview(repo: PathBuf) -> Result<String, CommandError> {
    blocking(move |g| Ok(worktrees::prune_preview(&g, &repo)?)).await
}

#[tauri::command]
pub async fn worktrees_prune(repo: PathBuf) -> Result<String, CommandError> {
    blocking(move |g| Ok(worktrees::prune(&g, &repo)?)).await
}

#[tauri::command]
pub async fn worktrees_compare(
    repo: PathBuf,
    base: String,
    other: String,
) -> Result<Comparison, CommandError> {
    blocking(move |g| Ok(worktrees::compare(&g, &repo, &base, &other)?)).await
}
