//! Paths inside a project that cannot be redirected by a planted link.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, Result};

/// Joins `relative` (with `/`) to `project`, refusing absolute paths, `..`,
/// and any existing part of the path that is a symbolic link (the rule of
/// version 1's `safe_project_path`).
pub fn join(project: &Path, relative: &str) -> Result<PathBuf> {
    let unsafe_path = || CoreError::rule("project.unsafe_path", relative);
    let rel = Path::new(relative);
    if relative.is_empty() || rel.is_absolute() {
        return Err(unsafe_path());
    }
    let mut current = project.to_path_buf();
    for part in rel.components() {
        match part {
            Component::Normal(name) => current.push(name),
            _ => return Err(unsafe_path()),
        }
        if fs::symlink_metadata(&current).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(unsafe_path());
        }
    }
    Ok(current)
}

/// Creates the folders of `relative` inside the project, refusing links.
pub fn create_dirs(project: &Path, relative: &str) -> Result<PathBuf> {
    let target = join(project, relative)?;
    fs::create_dir_all(&target)?;
    // A link planted between the check and the creation is caught here.
    join(project, relative)?;
    if !target.is_dir() {
        return Err(CoreError::rule("project.unsafe_path", relative));
    }
    Ok(target)
}

/// Writes a new file and never replaces one: an existing file, folder or
/// link at the path is an error (`project.file_exists`).
pub fn write_new(project: &Path, relative: &str, contents: &[u8]) -> Result<PathBuf> {
    let target = join(project, relative)?;
    if let Some(parent) = Path::new(relative).parent().and_then(|p| p.to_str())
        && !parent.is_empty()
    {
        create_dirs(project, parent)?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => CoreError::rule("project.file_exists", relative),
            _ => CoreError::Io(e),
        })?;
    file.write_all(contents)?;
    file.sync_all()?;
    Ok(target)
}

/// Whether a regular file (not a link) exists at `relative`.
pub fn is_file(project: &Path, relative: &str) -> bool {
    join(project, relative)
        .ok()
        .and_then(|p| fs::symlink_metadata(p).ok())
        .is_some_and(|m| m.is_file())
}

/// Reads a regular file of at most `limit` bytes; `None` when missing.
pub fn read_limited(project: &Path, relative: &str, limit: u64) -> Result<Option<Vec<u8>>> {
    let path = join(project, relative)?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => {
            if meta.len() > limit {
                return Err(CoreError::TooLarge(relative.to_string()));
            }
            Ok(Some(fs::read(&path)?))
        }
        Ok(_) => Err(CoreError::NotAFile(relative.to_string())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Text of a project path relative to the project, with `/`.
pub fn relative_text(project: &Path, path: &Path) -> String {
    path.strip_prefix(project)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
