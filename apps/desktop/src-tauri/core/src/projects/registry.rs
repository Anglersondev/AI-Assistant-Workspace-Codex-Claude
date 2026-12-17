//! The projects the app remembers: recents, favourites and each project's
//! profile (agent, model, effort, mode, account). Kept in `projects.json` in
//! the app's data folder; nothing is written inside the projects.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::agents::capabilities::safe_token;
use crate::agents::launch::WorkMode;
use crate::error::{CoreError, Result};
use crate::fsx;

use super::Lang;

/// Recents kept besides favourites (the limit of version 1).
pub const MAX_RECENTS: usize = 20;
const MAX_DISPLAY_NAME: usize = 120;

/// What a new session in the project starts with. Every field is optional:
/// empty means the app's or the CLI's default.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    #[serde(default)]
    pub agent: Option<Agent>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub mode: Option<WorkMode>,
    #[serde(default)]
    pub account: Option<String>,
    /// Language of the project's files, when the person chose one.
    #[serde(default)]
    pub language: Option<Lang>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    #[serde(default)]
    pub favorite: bool,
    /// Seconds since 1970.
    #[serde(default)]
    pub last_opened: u64,
    #[serde(default)]
    pub profile: Profile,
}

/// An entry as shown: with whether its folder still exists.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Listed {
    #[serde(flatten)]
    pub entry: Entry,
    pub exists: bool,
}

#[derive(Serialize, Deserialize, Default)]
struct File {
    #[serde(default)]
    projects: Vec<Entry>,
}

/// A project to add from another list (`Registry::import`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportItem {
    pub path: PathBuf,
    pub favorite: bool,
    pub last_opened: u64,
    pub profile: Profile,
}

/// What `Registry::import` did.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Imported {
    pub added: usize,
    pub already_listed: usize,
    pub favorites: usize,
    pub profiles: usize,
    /// Folders that no longer exist.
    pub missing: usize,
    /// Older recents beyond the 20 the list keeps.
    pub over_limit: usize,
}

pub struct Registry {
    file: PathBuf,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

impl Registry {
    pub fn new(file: PathBuf) -> Self {
        Registry { file }
    }

    pub fn at_default() -> Result<Self> {
        Ok(Registry::new(
            crate::paths::data_dir()?.join("projects.json"),
        ))
    }

    fn read(&self) -> Result<Vec<Entry>> {
        match fs::read(&self.file) {
            Ok(bytes) => Ok(serde_json::from_slice::<File>(&bytes)?.projects),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    fn write(&self, mut projects: Vec<Entry>) -> Result<()> {
        // Favourites stay; other entries keep only the most recent ones.
        projects.sort_by_key(|e| std::cmp::Reverse(e.last_opened));
        let mut recents = 0;
        projects.retain(|e| {
            if e.favorite {
                return true;
            }
            recents += 1;
            recents <= MAX_RECENTS
        });
        let text = serde_json::to_vec_pretty(&File { projects })?;
        fsx::write_atomic(&self.file, &text)
    }

    /// Favourites first, then by last opened.
    pub fn list(&self) -> Result<Vec<Listed>> {
        let mut entries = self.read()?;
        entries.sort_by(|a, b| {
            b.favorite
                .cmp(&a.favorite)
                .then(b.last_opened.cmp(&a.last_opened))
        });
        Ok(entries
            .into_iter()
            .map(|entry| Listed {
                exists: entry.path.is_dir(),
                entry,
            })
            .collect())
    }

    pub fn get(&self, path: &Path) -> Result<Option<Entry>> {
        Ok(self.read()?.into_iter().find(|e| e.path == path))
    }

    /// Adds the folder, or marks it as just opened. The path is stored in
    /// its canonical form so one folder is never listed twice.
    pub fn open(&self, path: &Path) -> Result<Entry> {
        let _changing = fsx::changing();
        let canonical = canonical_folder(path)?;
        let mut entries = self.read()?;
        let entry = match entries.iter_mut().find(|e| e.path == canonical) {
            Some(existing) => {
                existing.last_opened = now();
                existing.clone()
            }
            None => {
                let entry = Entry {
                    name: folder_name(&canonical),
                    path: canonical,
                    favorite: false,
                    last_opened: now(),
                    profile: Profile::default(),
                };
                entries.push(entry.clone());
                entry
            }
        };
        self.write(entries)?;
        Ok(entry)
    }

    fn update(&self, path: &Path, change: impl FnOnce(&mut Entry) -> Result<()>) -> Result<Entry> {
        let _changing = fsx::changing();
        let mut entries = self.read()?;
        let entry = entries
            .iter_mut()
            .find(|e| e.path == path)
            .ok_or_else(|| CoreError::rule("project.not_listed", path.display().to_string()))?;
        change(entry)?;
        let updated = entry.clone();
        self.write(entries)?;
        Ok(updated)
    }

    pub fn set_favorite(&self, path: &Path, favorite: bool) -> Result<Entry> {
        self.update(path, |e| {
            e.favorite = favorite;
            Ok(())
        })
    }

    /// Changes the name shown in the app; the folder is not renamed.
    pub fn rename(&self, path: &Path, name: &str) -> Result<Entry> {
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > MAX_DISPLAY_NAME
            || name.contains(char::is_control)
        {
            return Err(CoreError::rule("project.invalid_name", name));
        }
        self.update(path, |e| {
            e.name = name.to_string();
            Ok(())
        })
    }

    pub fn set_profile(&self, path: &Path, profile: Profile) -> Result<Entry> {
        validate_profile(&profile)?;
        self.update(path, |e| {
            e.profile = profile;
            Ok(())
        })
    }

    /// Adds projects remembered elsewhere (version 1, `migration`). A project
    /// already listed keeps its name, time and profile; it only becomes a
    /// favourite, or gets the profile when it has none. Folders that no
    /// longer exist are skipped.
    pub fn import(&self, items: &[ImportItem]) -> Result<Imported> {
        let _changing = fsx::changing();
        let mut entries = self.read()?;
        let mut summary = Imported::default();
        let mut wanted = Vec::new();
        for item in items {
            let Ok(canonical) = canonical_folder(&item.path) else {
                summary.missing += 1;
                continue;
            };
            let profile = if validate_profile(&item.profile).is_ok() {
                item.profile.clone()
            } else {
                Profile::default()
            };
            let with_profile = profile != Profile::default();
            match entries.iter_mut().find(|e| e.path == canonical) {
                Some(existing) => {
                    summary.already_listed += 1;
                    if item.favorite && !existing.favorite {
                        existing.favorite = true;
                        summary.favorites += 1;
                    }
                    if with_profile && existing.profile == Profile::default() {
                        existing.profile = profile;
                        summary.profiles += 1;
                    }
                }
                None => {
                    summary.added += 1;
                    summary.favorites += usize::from(item.favorite);
                    summary.profiles += usize::from(with_profile);
                    entries.push(Entry {
                        name: folder_name(&canonical),
                        path: canonical.clone(),
                        favorite: item.favorite,
                        last_opened: item.last_opened,
                        profile,
                    });
                }
            }
            wanted.push(canonical);
        }
        self.write(entries)?;
        // The list keeps 20 recents besides favourites, as version 1 did.
        let kept = self.read()?;
        summary.over_limit = wanted
            .iter()
            .filter(|path| !kept.iter().any(|e| &e.path == *path))
            .count();
        Ok(summary)
    }

    /// Removes the project from the list. Its folder is not touched.
    pub fn forget(&self, path: &Path) -> Result<()> {
        let _changing = fsx::changing();
        let mut entries = self.read()?;
        let before = entries.len();
        entries.retain(|e| e.path != path);
        if entries.len() == before {
            return Err(CoreError::rule(
                "project.not_listed",
                path.display().to_string(),
            ));
        }
        self.write(entries)
    }
}

/// Model and effort are checked again against the installed CLI when a
/// session starts (`agents::launch`); here they only need to be plain names.
pub fn validate_profile(profile: &Profile) -> Result<()> {
    for value in [&profile.model, &profile.effort].into_iter().flatten() {
        if !value.is_empty() && !safe_token(value) {
            return Err(CoreError::rule("project.invalid_profile", value.clone()));
        }
    }
    Ok(())
}

pub fn canonical_folder(path: &Path) -> Result<PathBuf> {
    let canonical = fs::canonicalize(path)
        .map_err(|_| CoreError::rule("project.missing", path.display().to_string()))?;
    if !canonical.is_dir() {
        return Err(CoreError::rule(
            "project.missing",
            path.display().to_string(),
        ));
    }
    Ok(strip_verbatim(canonical))
}

/// On Windows `canonicalize` returns `\\?\C:\…`; tools expect `C:\…`.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let text = path.display().to_string();
        if let Some(rest) = text.strip_prefix(r"\\?\")
            && !rest.starts_with("UNC\\")
        {
            return PathBuf::from(rest);
        }
    }
    path
}
