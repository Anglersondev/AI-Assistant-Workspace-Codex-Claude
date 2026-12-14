//! Copies of configuration files taken before the app changes anything, and
//! putting them back.
//!
//! A change is always: snapshot the files → compare again right before acting
//! (nothing may have changed since the preview) → store the snapshot here →
//! run the official command. Restoring first stores the current state, so a
//! restore can be undone too.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::fsx;

/// Files larger than this are not configuration; the app refuses to snapshot them.
pub const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;

const MANIFEST: &str = "manifest.json";
const FILES_DIR: &str = "files";
const SCHEMA: u32 = 1;

/// One file as it was when the preview was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSnapshot {
    pub path: PathBuf,
    /// `None` when the file did not exist.
    pub content: Option<Vec<u8>>,
    pub mode: Option<u32>,
}

/// Reads each path once. Folders, links and oversized files are refused,
/// because the app only ever backs up small configuration files.
pub fn snapshot(paths: &[PathBuf]) -> Result<Vec<FileSnapshot>> {
    let mut out: Vec<FileSnapshot> = Vec::new();
    for path in paths {
        if out.iter().any(|s| &s.path == path) {
            continue;
        }
        out.push(snapshot_one(path)?);
    }
    Ok(out)
}

fn snapshot_one(path: &Path) -> Result<FileSnapshot> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(FileSnapshot {
            path: path.to_path_buf(),
            content: None,
            mode: None,
        }),
        Err(error) => Err(error.into()),
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(CoreError::SymlinkTarget(path.display().to_string()))
        }
        Ok(meta) if !meta.is_file() => Err(CoreError::NotAFile(path.display().to_string())),
        Ok(meta) if meta.len() > MAX_FILE_BYTES => {
            Err(CoreError::TooLarge(path.display().to_string()))
        }
        Ok(meta) => Ok(FileSnapshot {
            path: path.to_path_buf(),
            content: Some(fs::read(path)?),
            mode: mode_of(&meta),
        }),
    }
}

/// Paths whose content is no longer what the snapshot holds.
pub fn changed_since(snapshots: &[FileSnapshot]) -> Vec<PathBuf> {
    snapshots
        .iter()
        .filter(|s| {
            let now = match fs::read(&s.path) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(_) => return true,
            };
            now != s.content
        })
        .map(|s| s.path.clone())
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub existed: bool,
    /// File name inside the backup's `files/` folder.
    pub stored_as: Option<String>,
    pub size: u64,
    pub mode: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub schema: u32,
    /// Seconds since the Unix epoch.
    pub created_at: u64,
    /// What the change was, for example `rtk-enable-claude`.
    pub label: String,
    /// The official command that ran after this backup, for the record.
    pub command: Vec<String>,
    pub files: Vec<Entry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupInfo {
    pub id: String,
    pub manifest: Manifest,
}

/// Stores the snapshot under `root/<id>/` and returns the id.
///
/// The folder is private to the user (0700, files 0600 on Unix): these are
/// copies of the user's own configuration and may contain anything they put there.
pub fn create(
    root: &Path,
    label: &str,
    command: &[String],
    files: &[FileSnapshot],
) -> Result<String> {
    fs::create_dir_all(root)?;
    restrict_dir(root)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let safe_label: String = label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let base = format!("{}-{safe_label}", utc_stamp(now));
    let (id, folder) = (0..1000)
        .map(|n| {
            if n == 0 {
                base.clone()
            } else {
                format!("{base}-{n}")
            }
        })
        .map(|id| {
            let folder = root.join(&id);
            (id, folder)
        })
        .find(|(_, folder)| fs::create_dir(folder).is_ok())
        .ok_or_else(|| CoreError::Io(std::io::Error::other("could not create a backup folder")))?;
    restrict_dir(&folder)?;
    let stored = folder.join(FILES_DIR);
    fs::create_dir(&stored)?;
    restrict_dir(&stored)?;

    let mut entries = Vec::new();
    for (index, file) in files.iter().enumerate() {
        let (stored_as, size) = match &file.content {
            Some(bytes) => {
                let name = format!("{index:03}");
                fsx::write_atomic(&stored.join(&name), bytes)?;
                restrict_file(&stored.join(&name))?;
                (Some(name), bytes.len() as u64)
            }
            None => (None, 0),
        };
        entries.push(Entry {
            path: file.path.clone(),
            existed: file.content.is_some(),
            stored_as,
            size,
            mode: file.mode,
        });
    }
    let manifest = Manifest {
        schema: SCHEMA,
        created_at: now,
        label: label.to_string(),
        command: command.to_vec(),
        files: entries,
    };
    let manifest_path = folder.join(MANIFEST);
    fsx::write_atomic(&manifest_path, &serde_json::to_vec_pretty(&manifest)?)?;
    restrict_file(&manifest_path)?;
    Ok(id)
}

/// Backups under `root`, newest first. Folders without a readable manifest are skipped.
pub fn list(root: &Path) -> Vec<BackupInfo> {
    let mut found: Vec<BackupInfo> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().to_string_lossy().into_owned();
            read_manifest(root, &id)
                .ok()
                .map(|manifest| BackupInfo { id, manifest })
        })
        .collect();
    found.sort_by(|a, b| {
        b.manifest
            .created_at
            .cmp(&a.manifest.created_at)
            .then(b.id.cmp(&a.id))
    });
    found
}

fn read_manifest(root: &Path, id: &str) -> Result<Manifest> {
    if id.is_empty() || id.contains(['/', '\\']) || id == "." || id == ".." {
        return Err(CoreError::UnknownBackup(id.to_string()));
    }
    let text = fs::read(root.join(id).join(MANIFEST))
        .map_err(|_| CoreError::UnknownBackup(id.to_string()))?;
    Ok(serde_json::from_slice(&text)?)
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreReport {
    /// Backup of the state just before restoring, so the restore can be undone.
    pub safety_backup: String,
    pub restored: Vec<PathBuf>,
    /// Files the change had created and the restore removed.
    pub removed: Vec<PathBuf>,
}

/// Puts every file of backup `id` back as it was. Files that did not exist
/// then are removed now. The current state is backed up first.
pub fn restore(root: &Path, id: &str) -> Result<RestoreReport> {
    let manifest = read_manifest(root, id)?;
    let paths: Vec<PathBuf> = manifest.files.iter().map(|e| e.path.clone()).collect();
    let current = snapshot(&paths)?;
    let safety_backup = create(
        root,
        &format!("before-restore-{}", manifest.label),
        &[],
        &current,
    )?;

    let stored = root.join(id).join(FILES_DIR);
    let mut restored = Vec::new();
    let mut removed = Vec::new();
    for entry in &manifest.files {
        match &entry.stored_as {
            Some(name) => {
                if name.contains(['/', '\\']) || name.starts_with('.') {
                    return Err(CoreError::UnknownBackup(id.to_string()));
                }
                let bytes = fs::read(stored.join(name))?;
                fsx::write_atomic(&entry.path, &bytes)?;
                set_mode(&entry.path, entry.mode)?;
                restored.push(entry.path.clone());
            }
            None => match fs::symlink_metadata(&entry.path) {
                Ok(meta) if meta.is_file() => {
                    fs::remove_file(&entry.path)?;
                    removed.push(entry.path.clone());
                }
                _ => {}
            },
        }
    }
    Ok(RestoreReport {
        safety_backup,
        restored,
        removed,
    })
}

/// `YYYYMMDD-HHMMSS` in UTC, without a date library.
pub fn utc_stamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        rest / 3600,
        (rest % 3600) / 60,
        rest % 60
    )
}

#[cfg(unix)]
fn mode_of(meta: &fs::Metadata) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    Some(meta.permissions().mode() & 0o7777)
}

#[cfg(not(unix))]
fn mode_of(_meta: &fs::Metadata) -> Option<u32> {
    None
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: Option<u32>) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(mode) = mode {
        fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: Option<u32>) -> Result<()> {
    Ok(())
}

#[cfg(unix)]
fn restrict_dir(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[cfg(unix)]
fn restrict_file(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[cfg(not(unix))]
fn restrict_dir(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(not(unix))]
fn restrict_file(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamp_matches_known_dates() {
        assert_eq!(utc_stamp(0), "19700101-000000");
        assert_eq!(utc_stamp(951_782_400), "20000229-000000");
        assert_eq!(utc_stamp(1_797_127_602), "20261213-020642");
    }
}
