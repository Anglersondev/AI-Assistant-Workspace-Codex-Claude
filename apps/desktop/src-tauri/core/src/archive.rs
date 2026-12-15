//! ZIP backups of a project and their restoration, with the rules of
//! version 1 (`desktop/core.py`, `lib/backup-excludes.txt`):
//!
//! - credentials, dependencies, caches and Git metadata are left out by
//!   default, and the person sees the list before saving;
//! - entries are named from the project folder (`<project>/…`), links are
//!   never followed, and the ZIP must be saved outside the project;
//! - a restore refuses encrypted entries, links, absolute paths, `..`,
//!   duplicate names, more than 100 000 entries or 20 GiB, checks free space,
//!   and always extracts into a new folder named after the ZIP.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::error::{CoreError, Result};
use crate::{secrets, timefmt};

/// Version 1's 52 rules. A rule matches one path component (`*` is any
/// text); `!rule` keeps a name another rule would leave out.
pub const EXCLUDES: &[&str] = &[
    ".git",
    ".env",
    ".env.*",
    "!.env.example",
    "!.env.sample",
    "!.env.template",
    ".npmrc",
    ".pypirc",
    ".netrc",
    ".git-credentials",
    ".htpasswd",
    ".aws",
    ".ssh",
    ".gnupg",
    ".kube",
    ".docker",
    ".terraform",
    "settings.local.json",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "*.keystore",
    "*.jks",
    "*.kdbx",
    "*.tfstate",
    "*.tfstate.backup",
    "node_modules",
    ".venv",
    "venv",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".tox",
    ".gradle",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".angular",
    ".turbo",
    ".parcel-cache",
    ".sass-cache",
    ".eslintcache",
    ".cache",
    "dist",
    "build",
    ".DS_Store",
];

pub const MAX_ENTRIES: u64 = 100_000;
pub const MAX_BYTES: u64 = 20 * 1024 * 1024 * 1024;
const LIST_LIMIT: usize = 200;

/// `*` matches any run of characters; letters compare without case.
fn glob(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().flat_map(char::to_lowercase).collect();
    let n: Vec<char> = name.chars().flat_map(char::to_lowercase).collect();
    let (mut pi, mut ni, mut star, mut mark) = (0, 0, None, 0);
    while ni < n.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if pi < p.len() && p[pi] == n[ni] {
            pi += 1;
            ni += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Whether a file or folder with this name is left out of a backup.
pub fn excluded(name: &str) -> bool {
    let matched = EXCLUDES
        .iter()
        .filter(|r| !r.starts_with('!'))
        .any(|r| glob(r, name));
    matched
        && !EXCLUDES
            .iter()
            .filter_map(|r| r.strip_prefix('!'))
            .any(|r| glob(r, name))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BackupPreview {
    pub project: PathBuf,
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    /// Paths left out by the rules (a folder stands for everything inside).
    pub excluded: Vec<String>,
    pub excluded_count: u64,
    /// Links are never followed nor stored.
    pub links: Vec<String>,
    pub suggested_name: String,
    pub token: String,
    /// Files that would go into the ZIP and hold something that looks like a
    /// credential, with the line of the first match. The value is never read
    /// out of the file into the preview.
    pub secrets: Vec<SecretHit>,
    /// Some files were too large, binary or past the scan budget.
    pub secrets_partial: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SecretHit {
    pub path: String,
    pub line: u32,
}

/// Files larger than this are not scanned for credentials.
pub const SCAN_FILE_LIMIT: u64 = 1024 * 1024;
/// The scan stops after reading this much, so a preview stays quick.
pub const SCAN_TOTAL_LIMIT: u64 = 64 * 1024 * 1024;
const SECRET_LIST_LIMIT: usize = 50;

/// Looks for the credential patterns of [`secrets`] in the text files that
/// would be archived.
fn scan_secrets(entries: &[(String, PathBuf, bool, u64, u32)]) -> (Vec<SecretHit>, bool) {
    let mut hits = Vec::new();
    let mut partial = false;
    let mut budget = SCAN_TOTAL_LIMIT;
    for (relative, path, is_dir, size, _) in entries {
        if *is_dir {
            continue;
        }
        if *size > SCAN_FILE_LIMIT || *size > budget {
            partial = true;
            continue;
        }
        let Ok(bytes) = fs::read(path) else {
            partial = true;
            continue;
        };
        budget -= bytes.len() as u64;
        // A NUL byte early on marks a binary file (images, archives…).
        if bytes.iter().take(8192).any(|b| *b == 0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        if let Some(found) = secrets::find(&text).first() {
            if hits.len() >= SECRET_LIST_LIMIT {
                partial = true;
                break;
            }
            let line = text[..found.start].bytes().filter(|b| *b == b'\n').count() as u32 + 1;
            hits.push(SecretHit {
                path: relative.clone(),
                line,
            });
        }
    }
    (hits, partial)
}

struct Walk {
    entries: Vec<(String, PathBuf, bool, u64, u32)>,
    excluded: Vec<String>,
    excluded_count: u64,
    links: Vec<String>,
}

fn walk(project: &Path) -> Result<Walk> {
    let mut out = Walk {
        entries: Vec::new(),
        excluded: Vec::new(),
        excluded_count: 0,
        links: Vec::new(),
    };
    let mut stack: Vec<(PathBuf, String)> = vec![(project.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        let mut children: Vec<_> = fs::read_dir(&dir)?.flatten().collect();
        children.sort_by_key(|e| e.file_name());
        for child in children {
            let name = child.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let meta = fs::symlink_metadata(child.path())?;
            if meta.file_type().is_symlink() {
                if out.links.len() < LIST_LIMIT {
                    out.links.push(relative);
                }
                continue;
            }
            if excluded(&name) {
                out.excluded_count += 1;
                if out.excluded.len() < LIST_LIMIT {
                    out.excluded.push(relative);
                }
                continue;
            }
            let mode = permissions(&meta);
            if meta.is_dir() {
                out.entries
                    .push((relative.clone(), child.path(), true, 0, mode));
                stack.push((child.path(), relative));
            } else if meta.is_file() {
                out.entries
                    .push((relative, child.path(), false, meta.len(), mode));
            }
            if out.entries.len() as u64 > MAX_ENTRIES {
                return Err(CoreError::rule(
                    "archive.too_many",
                    project.display().to_string(),
                ));
            }
        }
    }
    out.entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

#[cfg(unix)]
fn permissions(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o777
}

#[cfg(not(unix))]
fn permissions(meta: &fs::Metadata) -> u32 {
    if meta.is_dir() { 0o755 } else { 0o644 }
}

fn fingerprint(entries: &[(String, PathBuf, bool, u64, u32)]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for (relative, ..) in entries {
        for b in relative.bytes().chain([0u8]) {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{hash:016x}")
}

fn project_name(project: &Path) -> String {
    project
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project".into())
}

pub fn backup_preview(project: &Path) -> Result<BackupPreview> {
    let walked = walk(project)?;
    let files = walked.entries.iter().filter(|e| !e.2).count() as u64;
    let bytes = walked.entries.iter().map(|e| e.3).sum();
    let (secrets, secrets_partial) = scan_secrets(&walked.entries);
    Ok(BackupPreview {
        secrets,
        secrets_partial,
        project: project.to_path_buf(),
        files,
        folders: walked.entries.len() as u64 - files,
        bytes,
        excluded: walked.excluded,
        excluded_count: walked.excluded_count,
        links: walked.links,
        suggested_name: format!(
            "{}-{}.zip",
            project_name(project),
            timefmt::stamp(timefmt::now_secs())
        ),
        token: fingerprint(&walked.entries),
    })
}

fn zip_time(meta: &fs::Metadata) -> DateTime {
    let secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default();
    let (y, m, d) = timefmt::civil_from_days(secs.div_euclid(86_400));
    let t = secs.rem_euclid(86_400);
    if !(1980..=2107).contains(&y) {
        return DateTime::default();
    }
    DateTime::from_date_and_time(
        y as u16,
        m as u8,
        d as u8,
        (t / 3600) as u8,
        ((t % 3600) / 60) as u8,
        (t % 60) as u8,
    )
    .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BackupDone {
    pub path: PathBuf,
    pub files: u64,
    pub bytes: u64,
}

/// Writes the ZIP. `token` comes from the preview: if files were added or
/// removed since, the person must review the list again. `leave_out` names
/// files of the preview (such as those with credentials) to skip; a name that
/// is not a file of the project is refused.
pub fn backup_create(
    project: &Path,
    destination: &Path,
    token: &str,
    leave_out: &[String],
) -> Result<BackupDone> {
    let project = fs::canonicalize(project)?;
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| CoreError::NoParent(destination.display().to_string()))?;
    let parent = fs::canonicalize(parent)?;
    if parent.starts_with(&project) {
        return Err(CoreError::rule(
            "archive.inside_project",
            destination.display().to_string(),
        ));
    }
    let file_name = destination
        .file_name()
        .ok_or_else(|| CoreError::NoParent(destination.display().to_string()))?;
    let destination = parent.join(file_name);
    let walked = walk(&project)?;
    if fingerprint(&walked.entries) != token {
        return Err(CoreError::rule(
            "archive.changed",
            project.display().to_string(),
        ));
    }
    for name in leave_out {
        if !walked.entries.iter().any(|e| !e.2 && &e.0 == name) {
            return Err(CoreError::rule("archive.unknown_file", name.clone()));
        }
    }
    // Reserve the name: an existing file is never replaced.
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => {
                CoreError::rule("archive.exists", destination.display().to_string())
            }
            _ => CoreError::Io(e),
        })?;
    let temporary = parent.join(format!(
        ".{}.{}.partial",
        file_name.to_string_lossy(),
        std::process::id()
    ));
    let result = (|| -> Result<BackupDone> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let mut zip = ZipWriter::new(file);
        let root = project_name(&project);
        let (mut files, mut bytes) = (0u64, 0u64);
        zip.add_directory(
            format!("{root}/"),
            SimpleFileOptions::default().unix_permissions(0o755),
        )
        .map_err(zip_error)?;
        for (relative, path, is_dir, _, mode) in &walked.entries {
            if !*is_dir && leave_out.contains(relative) {
                continue;
            }
            let name = format!("{root}/{relative}");
            let meta = fs::symlink_metadata(path)?;
            if meta.file_type().is_symlink() {
                continue;
            }
            let options = SimpleFileOptions::default()
                .unix_permissions(*mode)
                .last_modified_time(zip_time(&meta));
            if *is_dir {
                zip.add_directory(format!("{name}/"), options)
                    .map_err(zip_error)?;
                continue;
            }
            let options = options
                .compression_method(CompressionMethod::Deflated)
                .large_file(meta.len() >= u64::from(u32::MAX));
            zip.start_file(name, options).map_err(zip_error)?;
            let mut source = File::open(path)?;
            bytes += io::copy(&mut source, &mut zip)?;
            files += 1;
        }
        let mut file = zip.finish().map_err(zip_error)?;
        file.flush()?;
        file.sync_all()?;
        fs::rename(&temporary, &destination)?;
        Ok(BackupDone {
            path: destination.clone(),
            files,
            bytes,
        })
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
        // Only the empty reservation made above.
        if fs::metadata(&destination).is_ok_and(|m| m.len() == 0) {
            let _ = fs::remove_file(&destination);
        }
    }
    result
}

fn zip_error(error: zip::result::ZipError) -> CoreError {
    match error {
        zip::result::ZipError::Io(e) => CoreError::Io(e),
        other => CoreError::rule("archive.invalid_zip", other.to_string()),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Problem {
    pub code: &'static str,
    pub entry: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RestorePreview {
    pub zip: PathBuf,
    /// The new folder, named after the ZIP.
    pub folder_name: String,
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    pub top_level: Vec<String>,
    /// The one folder the ZIP keeps everything in, as this app's backups
    /// do. Its contents go straight into the new folder.
    pub inner_folder: Option<String>,
    pub problems: Vec<Problem>,
}

struct Entry {
    index: usize,
    path: String,
    is_dir: bool,
    size: u64,
    mode: Option<u32>,
}

/// Splits an entry name into safe parts, or `None`.
fn safe_parts(name: &str) -> Option<Vec<String>> {
    let name = name.strip_prefix("./").unwrap_or(name);
    let trimmed = name.strip_suffix('/').unwrap_or(name);
    if trimmed.is_empty() || trimmed.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for part in trimmed.split('/') {
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.contains(['\\', ':', '\0'])
            || part.chars().any(char::is_control)
        {
            return None;
        }
        parts.push(part.to_string());
    }
    Some(parts)
}

fn inspect(zip_path: &Path) -> Result<(RestorePreview, Vec<Entry>)> {
    let file = File::open(zip_path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => {
            CoreError::rule("archive.not_found", zip_path.display().to_string())
        }
        _ => error.into(),
    })?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    let stem = zip_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut preview = RestorePreview {
        zip: zip_path.to_path_buf(),
        folder_name: stem.clone(),
        files: 0,
        folders: 0,
        bytes: 0,
        top_level: Vec::new(),
        inner_folder: None,
        problems: Vec::new(),
    };
    if crate::projects::names::validate_project_name(&stem).is_err() {
        preview.problems.push(Problem {
            code: "folder_name",
            entry: stem,
        });
    }
    if archive.len() as u64 > MAX_ENTRIES {
        preview.problems.push(Problem {
            code: "too_many",
            entry: archive.len().to_string(),
        });
        return Ok((preview, Vec::new()));
    }
    let mut entries = Vec::new();
    let mut seen_files: BTreeSet<String> = BTreeSet::new();
    let mut seen_dirs: BTreeSet<String> = BTreeSet::new();
    let mut top: BTreeSet<String> = BTreeSet::new();
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index).map_err(zip_error)?;
        let name = entry.name().map_err(zip_error)?.into_owned();
        let problem = |code| Problem {
            code,
            entry: name.chars().take(300).collect(),
        };
        if entry.encrypted() {
            preview.problems.push(problem("encrypted"));
            continue;
        }
        if entry.is_symlink() {
            preview.problems.push(problem("link"));
            continue;
        }
        if !matches!(
            entry.compression(),
            CompressionMethod::Stored | CompressionMethod::Deflated
        ) {
            preview.problems.push(problem("unsupported"));
            continue;
        }
        let Some(parts) = safe_parts(&name) else {
            preview.problems.push(problem("unsafe_path"));
            continue;
        };
        let is_dir = entry.is_dir();
        let path = parts.join("/");
        let key = path.to_lowercase();
        // A name used twice (in any letter case, which macOS and Windows
        // treat as the same), or a file where a folder is needed.
        let clash = if is_dir {
            seen_files.contains(&key) || !seen_dirs.insert(key.clone())
        } else {
            seen_dirs.contains(&key) || !seen_files.insert(key.clone())
        };
        let parent_is_file =
            (1..parts.len()).any(|n| seen_files.contains(&parts[..n].join("/").to_lowercase()));
        if clash || parent_is_file {
            preview.problems.push(problem("duplicate"));
            continue;
        }
        top.insert(parts[0].clone());
        if is_dir {
            preview.folders += 1;
        } else {
            preview.files += 1;
            preview.bytes = preview.bytes.saturating_add(entry.size());
        }
        entries.push(Entry {
            index,
            path,
            is_dir,
            size: entry.size(),
            mode: entry.unix_mode(),
        });
    }
    // A folder recorded after a file with the same name inside it.
    for entry in &entries {
        let parts: Vec<&str> = entry.path.split('/').collect();
        if (1..parts.len()).any(|n| seen_files.contains(&parts[..n].join("/").to_lowercase())) {
            preview.problems.push(Problem {
                code: "duplicate",
                entry: entry.path.clone(),
            });
        }
    }
    // Everything inside one folder (`loja/...`): restoring it as is would
    // put the project one level down, in `<zip name>/loja`.
    if let [root] = top.iter().collect::<Vec<_>>()[..] {
        let root = root.clone();
        let prefix = format!("{root}/");
        let wrapped = entries
            .iter()
            .all(|e| (e.is_dir && e.path == root) || e.path.starts_with(&prefix))
            && entries.iter().any(|e| e.path.starts_with(&prefix));
        if wrapped {
            let before = entries.len();
            entries.retain(|e| e.path != root);
            preview.folders -= (before - entries.len()) as u64;
            for entry in &mut entries {
                entry.path = entry.path[prefix.len()..].to_string();
            }
            top = entries
                .iter()
                .filter_map(|e| e.path.split('/').next().map(str::to_string))
                .collect();
            preview.inner_folder = Some(root);
        }
    }
    if preview.bytes > MAX_BYTES {
        preview.problems.push(Problem {
            code: "too_large",
            entry: preview.bytes.to_string(),
        });
    }
    preview.top_level = top.into_iter().take(LIST_LIMIT).collect();
    Ok((preview, entries))
}

pub fn restore_preview(zip_path: &Path) -> Result<RestorePreview> {
    Ok(inspect(zip_path)?.0)
}

#[cfg(unix)]
fn free_space(folder: &Path) -> Option<u64> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` is a valid C string and `stats` a writable struct.
    let result = unsafe { libc::statvfs(path.as_ptr(), &mut stats) };
    #[allow(clippy::unnecessary_cast)]
    let free = (stats.f_bavail as u64).saturating_mul(stats.f_frsize as u64);
    (result == 0).then_some(free)
}

#[cfg(not(unix))]
fn free_space(_folder: &Path) -> Option<u64> {
    None
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}

/// Extracts into `<destination>/<zip name>`, a folder that must not exist.
/// Everything goes to a hidden folder first, which is renamed at the end, so
/// a failed restore never leaves a half-filled project behind.
pub fn restore(zip_path: &Path, destination: &Path) -> Result<PathBuf> {
    let (preview, entries) = inspect(zip_path)?;
    if let Some(problem) = preview.problems.first() {
        return Err(CoreError::rule("archive.unsafe_zip", problem.entry.clone()));
    }
    let destination = fs::canonicalize(destination)?;
    let target = destination.join(&preview.folder_name);
    if fs::symlink_metadata(&target).is_ok() {
        return Err(CoreError::rule(
            "archive.conflict",
            target.display().to_string(),
        ));
    }
    if let Some(free) = free_space(&destination)
        && free < preview.bytes.saturating_add(16 * 1024 * 1024)
    {
        return Err(CoreError::rule(
            "archive.no_space",
            preview.bytes.to_string(),
        ));
    }
    let staging = destination.join(format!(
        ".{}.restoring-{}",
        preview.folder_name,
        std::process::id()
    ));
    fs::create_dir(&staging)?;
    set_mode(&staging, 0o700)?;
    let result = (|| -> Result<()> {
        let mut archive = ZipArchive::new(File::open(zip_path)?).map_err(zip_error)?;
        for entry in &entries {
            let path = entry
                .path
                .split('/')
                .fold(staging.clone(), |p, part| p.join(part));
            if entry.is_dir {
                fs::create_dir_all(&path)?;
                continue;
            }
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            let mut source = archive.by_index(entry.index).map_err(zip_error)?;
            // Never more than the size the entry declares.
            let written = io::copy(&mut (&mut source).take(entry.size + 1), &mut out)?;
            if written != entry.size {
                return Err(CoreError::rule("archive.invalid_zip", entry.path.clone()));
            }
            out.sync_all()?;
            // Execute bits are kept; set-id and sticky bits are not.
            let mode = entry
                .mode
                .map(|m| m & 0o755)
                .filter(|m| *m & 0o600 == 0o600);
            set_mode(&path, mode.unwrap_or(0o644))?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    if fs::symlink_metadata(&target).is_ok() {
        let _ = fs::remove_dir_all(&staging);
        return Err(CoreError::rule(
            "archive.conflict",
            target.display().to_string(),
        ));
    }
    // Private while it fills; an ordinary folder once complete.
    set_mode(&staging, 0o755)?;
    fs::rename(&staging, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_cover_credentials_dependencies_and_caches() {
        for name in [
            ".git",
            ".env",
            ".env.local",
            ".ENV.production",
            "id_ed25519",
            "server.pem",
            "a.KEY",
            "node_modules",
            "__pycache__",
            "dist",
            ".DS_Store",
            "x.tfstate.backup",
            "settings.local.json",
        ] {
            assert!(excluded(name), "{name}");
        }
        for name in [
            ".env.example",
            ".env.sample",
            ".env.template",
            "src",
            "README.md",
            "keys.md",
            "env",
        ] {
            assert!(!excluded(name), "{name}");
        }
        assert_eq!(EXCLUDES.len(), 52);
    }

    #[test]
    fn entry_names_must_stay_inside() {
        assert_eq!(safe_parts("./a/b.txt").unwrap(), ["a", "b.txt"]);
        assert_eq!(safe_parts("a/").unwrap(), ["a"]);
        for bad in [
            "/etc/passwd",
            "../x",
            "a/../../x",
            "a//b",
            "a/./b",
            "C:/x",
            "a\\..\\b",
            "",
        ] {
            assert!(safe_parts(bad).is_none(), "{bad}");
        }
    }
}
