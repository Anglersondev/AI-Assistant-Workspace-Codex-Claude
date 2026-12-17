//! File writes that never leave a half-written file behind.

#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{CoreError, Result};

static CHANGES: Mutex<()> = Mutex::new(());

/// Held while one of the app's own lists (projects, prompts, accounts) is
/// read, changed and written back. Commands run on several threads; without
/// it two changes made at the same moment both start from the old file and
/// the second write drops the first one.
///
/// Take it once, at the start of the change, and never while already holding
/// it. A thread that failed while holding it left the file as it was (the
/// write is atomic), so the lock is simply taken over.
pub fn changing() -> MutexGuard<'static, ()> {
    CHANGES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Writes `contents` to `target` atomically: a temporary file in the same
/// folder is written, flushed to disk and renamed over the target.
///
/// Refuses when `target` is a symbolic link, so a planted link cannot redirect
/// the write to another file. Keeps the existing file's permissions on Unix.
pub fn write_atomic(target: &Path, contents: &[u8]) -> Result<()> {
    if let Ok(meta) = fs::symlink_metadata(target)
        && meta.file_type().is_symlink()
    {
        return Err(CoreError::SymlinkTarget(target.display().to_string()));
    }
    let folder = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| CoreError::NoParent(target.display().to_string()))?;
    fs::create_dir_all(folder)?;

    let temporary = temporary_name(folder, target);
    let result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(contents)?;
        file.sync_all()?;
        copy_permissions(target, &temporary)?;
        fs::rename(&temporary, target)?;
        sync_folder(folder);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn temporary_name(folder: &Path, target: &Path) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    folder.join(format!(".{name}.{}.{stamp}.tmp", std::process::id()))
}

#[cfg(unix)]
fn copy_permissions(from: &Path, to: &Path) -> Result<()> {
    if let Ok(meta) = fs::metadata(from) {
        fs::set_permissions(to, meta.permissions())?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn copy_permissions(_from: &Path, _to: &Path) -> Result<()> {
    Ok(())
}

#[cfg(unix)]
fn sync_folder(folder: &Path) {
    if let Ok(handle) = File::open(folder) {
        let _ = handle.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_folder(_folder: &Path) {}
