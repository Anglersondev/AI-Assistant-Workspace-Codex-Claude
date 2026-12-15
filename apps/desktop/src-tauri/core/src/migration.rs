//! What version 1 ("Assistente IA") remembered outside the projects: recent
//! and favourite projects, the default folder for new projects, the
//! language and, per project, the agent, model, effort and mode used last.
//! This module finds those and reads only those.
//!
//! Where version 1 kept them (from its own source, branch `backup/v1-pre-v2`):
//!
//! - The state folder of the Bash, PowerShell and Python front ends:
//!   `$ASSISTENTE_STATE_DIR`, or macOS `~/Library/Application Support/Assistente IA Mac`
//!   (Bash), Linux and the Python panel `${XDG_STATE_HOME:-~/.local/state}/assistente-ia`,
//!   Windows `%LOCALAPPDATA%\Assistente IA`. Files read: `recents`,
//!   `language`, `desktop.json` (`favorites`, `parent`, `language`) and, for
//!   each of those projects, `projects/<SHA-256 of the path>/` (`tool`,
//!   `<tool>.model`, `<tool>.effort`, `<tool>.mode`).
//! - The macOS app's preferences, domain `dev.anglerson.assistente-ia`:
//!   `pinnedProjects` (one path per line) and `projectParent`, read as XML
//!   with `defaults export <domain> -`.
//!
//! Nothing else is opened. Version 1 kept no password or token in those
//! places, and sign-ins stay with each CLI; even so, a value that looks like
//! a credential is dropped instead of imported.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::agents::Agent;
use crate::agents::capabilities::safe_token;
use crate::agents::launch::WorkMode;
use crate::process::{self, Invocation};
use crate::projects::registry::{ImportItem, Profile};
use crate::secrets;

/// Overrides the state folder in every front end of version 1.
pub const STATE_DIR_ENV: &str = "ASSISTENTE_STATE_DIR";
/// Preferences domain of the version 1 macOS app.
pub const MAC_DOMAIN: &str = "dev.anglerson.assistente-ia";

/// Larger files are not version 1's: they are skipped.
const MAX_FILE: u64 = 64 * 1024;
/// Version 1 kept 20 recents; favourites had no limit.
const MAX_PROJECTS: usize = 200;
/// Top-level names looked at when counting what is left out.
const MAX_NAMES: usize = 2000;

/// A project version 1 remembered.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct V1Project {
    pub path: PathBuf,
    /// The folder is still there. Missing folders are shown, not imported.
    pub exists: bool,
    pub recent: bool,
    pub favorite: bool,
    /// Seconds since 1970. Version 1 kept no dates: the newest recent gets
    /// the time the list was last written, and each one after it a second
    /// less, which keeps the order.
    pub last_opened: u64,
    pub profile: Profile,
}

/// Things version 1 kept that are not imported, and why (said in the
/// interface): the new app has its own version of each.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Left {
    /// `usage/`: token use cached for the Claude status line.
    UsageCache,
    /// `rtk-off-*`, `opt-*-off`: RTK and optimisation switches.
    RtkSwitches,
    /// `projects/*/checks.json`: commands to check a project.
    ProjectChecks,
    /// Other options of the panel or of the macOS app.
    OtherOptions,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LeftOut {
    pub what: Left,
    pub count: usize,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Found {
    /// The folders read and, on a Mac, the preferences domain.
    pub sources: Vec<String>,
    pub projects: Vec<V1Project>,
    /// Default folder for new projects, when it still exists.
    pub parent: Option<PathBuf>,
    /// `en`, `pt-BR`, `es` or `auto`.
    pub language: Option<String>,
    pub left_out: Vec<LeftOut>,
}

impl Found {
    pub fn is_empty(&self) -> bool {
        self.projects.is_empty() && self.parent.is_none() && self.language.is_none()
    }
}

/// What to read.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub state_dirs: Vec<PathBuf>,
    /// `defaults export dev.anglerson.assistente-ia -`, on a Mac.
    pub mac_defaults: Option<String>,
}

// ---- Where ---------------------------------------------------------------

/// The environment the candidate folders depend on.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub os: &'static str,
    pub home: Option<PathBuf>,
    pub override_dir: Option<PathBuf>,
    pub xdg_state_home: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
}

impl Places {
    pub fn from_env() -> Self {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        Places {
            os: std::env::consts::OS,
            home: dirs::home_dir(),
            override_dir: var(STATE_DIR_ENV),
            xdg_state_home: var("XDG_STATE_HOME"),
            local_app_data: var("LOCALAPPDATA"),
        }
    }
}

/// Every folder version 1 may have used on this system, most likely first.
pub fn candidate_dirs(places: &Places) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = &places.override_dir {
        dirs.push(dir.clone());
    }
    let xdg = || {
        places
            .xdg_state_home
            .clone()
            .or_else(|| places.home.as_ref().map(|h| h.join(".local").join("state")))
            .map(|base| base.join("assistente-ia"))
    };
    match places.os {
        "windows" => {
            let base = places.local_app_data.clone().or_else(|| {
                places
                    .home
                    .as_ref()
                    .map(|h| h.join("AppData").join("Local"))
            });
            dirs.extend(base.map(|b| b.join("Assistente IA")));
        }
        "macos" => {
            dirs.extend(places.home.as_ref().map(|h| {
                h.join("Library")
                    .join("Application Support")
                    .join("Assistente IA Mac")
            }));
            // The Python panel used the XDG folder on a Mac too.
            dirs.extend(xdg());
        }
        _ => dirs.extend(xdg()),
    }
    let mut seen = HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    dirs
}

/// The candidates that hold something of version 1. Only looks at names:
/// cheap enough to run when the app opens.
pub fn present_dirs(places: &Places) -> Vec<PathBuf> {
    candidate_dirs(places)
        .into_iter()
        .filter(|dir| {
            ["recents", "desktop.json"]
                .iter()
                .any(|f| is_file(&dir.join(f)))
        })
        .collect()
}

/// Runs `defaults export dev.anglerson.assistente-ia -` (XML on standard
/// output, `man defaults`). `None` when the domain does not exist.
pub fn read_mac_defaults(program: &Path) -> Option<String> {
    let output = process::run(
        &Invocation::new(program)
            .args(["export", MAC_DOMAIN, "-"])
            .timeout(Duration::from_secs(10)),
    )
    .ok()?;
    (output.success() && output.stdout.contains("<plist")).then_some(output.stdout)
}

// ---- Reading ------------------------------------------------------------

fn is_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

/// A small text file, never through a link.
fn read_small(path: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE {
        return None;
    }
    let text = String::from_utf8(fs::read(path).ok()?).ok()?;
    Some(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

fn first_word(path: &Path) -> Option<String> {
    let text = read_small(path)?;
    let word = text.lines().next()?.trim();
    (!word.is_empty()).then(|| word.to_string())
}

fn modified(path: &Path) -> Option<u64> {
    let time = fs::symlink_metadata(path).ok()?.modified().ok()?;
    time.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// A path as version 1 wrote it: absolute, on one line, nothing that looks
/// like a credential.
fn clean_path(line: &str) -> Option<PathBuf> {
    let line = line.trim_end_matches('\r');
    if line.trim().is_empty() || line.chars().any(char::is_control) || secrets::contains(line) {
        return None;
    }
    let path = PathBuf::from(line);
    path.is_absolute().then_some(path)
}

fn language(value: &str) -> Option<String> {
    match value.trim() {
        "pt-BR" | "en" | "es" => Some(value.trim().to_string()),
        "automatic" | "auto" => Some("auto".into()),
        _ => None,
    }
}

/// The folder of one project's preferences: SHA-256 of the path as text,
/// in lower-case hex, as all three front ends computed it.
pub fn preference_key(path: &Path) -> String {
    let digest = Sha256::digest(path.to_string_lossy().as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn token(path: &Path) -> Option<String> {
    first_word(path).filter(|v| safe_token(v) && !secrets::contains(v))
}

/// Agent, model, effort and mode, from a project's preferences folder, or
/// the agent alone from `.assistente-ia/tool` inside the project. Also says
/// whether version 1 kept check commands for it (`checks.json`).
fn profile(state_dirs: &[PathBuf], project: &Path) -> (Profile, bool) {
    let key = preference_key(project);
    let mut checks = false;
    for dir in state_dirs {
        let prefs = dir.join("projects").join(&key);
        checks |= is_file(&prefs.join("checks.json"));
        let agent = match first_word(&prefs.join("tool")).as_deref() {
            Some("codex") => Agent::Codex,
            Some("claude") => Agent::Claude,
            _ => continue,
        };
        let name = agent.program_name();
        let mode = match first_word(&prefs.join(format!("{name}.mode"))).as_deref() {
            Some("planejar") => Some(WorkMode::Plan),
            Some("trabalhar") => Some(WorkMode::Work),
            _ => None,
        };
        let profile = Profile {
            agent: Some(agent),
            model: token(&prefs.join(format!("{name}.model"))),
            effort: token(&prefs.join(format!("{name}.effort"))),
            mode,
            ..Profile::default()
        };
        return (profile, checks);
    }
    let agent = match first_word(&project.join(".assistente-ia").join("tool")).as_deref() {
        Some("codex") => Some(Agent::Codex),
        Some("claude") => Some(Agent::Claude),
        _ => None,
    };
    (
        Profile {
            agent,
            ..Profile::default()
        },
        checks,
    )
}

/// What one state folder holds.
#[derive(Default)]
struct StateDir {
    recents: Vec<PathBuf>,
    favorites: Vec<PathBuf>,
    parent: Option<PathBuf>,
    language: Option<String>,
    newest: Option<u64>,
    usage: usize,
    switches: usize,
    other_options: usize,
}

fn read_state_dir(dir: &Path) -> StateDir {
    let mut state = StateDir::default();
    if let Some(text) = read_small(&dir.join("recents")) {
        state.recents = text.lines().filter_map(clean_path).collect();
        state.newest = modified(&dir.join("recents"));
    }
    state.language = first_word(&dir.join("language")).and_then(|v| language(&v));
    if let Some(text) = read_small(&dir.join("desktop.json"))
        && let Ok(serde_json::Value::Object(config)) = serde_json::from_str(&text)
    {
        for (key, value) in &config {
            match (key.as_str(), value) {
                ("favorites", serde_json::Value::Array(items)) => {
                    state.favorites = items
                        .iter()
                        .filter_map(|v| v.as_str())
                        .filter_map(clean_path)
                        .collect();
                }
                ("parent", serde_json::Value::String(text)) => state.parent = clean_path(text),
                ("language", serde_json::Value::String(text)) => {
                    if state.language.is_none() {
                        state.language = language(text);
                    }
                }
                _ => state.other_options += 1,
            }
        }
        state.newest = state.newest.max(modified(&dir.join("desktop.json")));
    }
    if let Ok(entries) = fs::read_dir(dir.join("usage")) {
        state.usage = entries.take(MAX_NAMES).count();
    }
    if let Ok(entries) = fs::read_dir(dir) {
        state.switches = entries
            .take(MAX_NAMES)
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.starts_with("rtk-off-") || (name.starts_with("opt-") && name.ends_with("-off"))
            })
            .count();
    }
    state
}

/// Preferences of the version 1 macOS app.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MacPrefs {
    pub project_parent: Option<String>,
    pub pinned: Vec<String>,
    /// Other keys (updates, compression, groups): left out.
    pub other_keys: usize,
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|&e| e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Skips one plist value; returns its text when it is a `<string>`.
fn take_value(s: &str) -> Option<(Option<String>, &str)> {
    if let Some(rest) = s.strip_prefix("<string/>") {
        return Some((Some(String::new()), rest));
    }
    if let Some(rest) = s.strip_prefix("<string>") {
        let end = rest.find("</string>")?;
        return Some((Some(unescape(&rest[..end])), &rest[end + 9..]));
    }
    let inner = s.strip_prefix('<')?;
    let close = inner.find('>')?;
    let tag = &inner[..close];
    if tag.ends_with('/') {
        return Some((None, &inner[close + 1..]));
    }
    let (open, end) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut depth = 1;
    let mut at = close + 1;
    while depth > 0 {
        let body = &inner[at..];
        let next_end = body.find(&end)?;
        match body.find(&open).filter(|&o| o < next_end) {
            Some(o) => {
                depth += 1;
                at += o + open.len();
            }
            None => {
                depth -= 1;
                at += next_end + end.len();
            }
        }
    }
    Some((None, &inner[at..]))
}

/// Reads the top-level keys of `defaults export … -`.
pub fn parse_mac_defaults(xml: &str) -> MacPrefs {
    let mut prefs = MacPrefs::default();
    let Some(start) = xml.find("<dict>") else {
        return prefs;
    };
    let mut rest = &xml[start + "<dict>".len()..];
    loop {
        rest = rest.trim_start();
        let Some(after) = rest.strip_prefix("<key>") else {
            break;
        };
        let Some(end) = after.find("</key>") else {
            break;
        };
        let key = unescape(&after[..end]);
        let Some((value, next)) = take_value(after[end + 6..].trim_start()) else {
            break;
        };
        rest = next;
        match (key.as_str(), value) {
            ("projectParent", Some(text)) => {
                prefs.project_parent = (!text.trim().is_empty()).then_some(text);
            }
            ("pinnedProjects", Some(text)) => {
                prefs.pinned = text
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .map(str::to_string)
                    .collect();
            }
            _ => prefs.other_keys += 1,
        }
    }
    prefs
}

// ---- Scan ---------------------------------------------------------------

/// Reads what version 1 left, in the folders and preferences given.
pub fn scan(inputs: &Inputs) -> Found {
    let mut found = Found::default();
    let mut recents: Vec<PathBuf> = Vec::new();
    let mut favorites: Vec<PathBuf> = Vec::new();
    let mut newest: Option<u64> = None;
    let mut usage = 0;
    let mut switches = 0;
    let mut other_options = 0;
    let mut dirs_read = Vec::new();

    for dir in &inputs.state_dirs {
        let state = read_state_dir(dir);
        let anything = !state.recents.is_empty()
            || !state.favorites.is_empty()
            || state.parent.is_some()
            || state.language.is_some()
            || state.usage + state.switches + state.other_options > 0;
        if !anything {
            continue;
        }
        found.sources.push(dir.display().to_string());
        dirs_read.push(dir.clone());
        recents.extend(state.recents);
        favorites.extend(state.favorites);
        if found.parent.is_none() {
            found.parent = state.parent.filter(|p| p.is_dir());
        }
        if found.language.is_none() {
            found.language = state.language;
        }
        newest = newest.max(state.newest);
        usage += state.usage;
        switches += state.switches;
        other_options += state.other_options;
    }

    if let Some(xml) = &inputs.mac_defaults {
        let mac = parse_mac_defaults(xml);
        if mac.project_parent.is_some() || !mac.pinned.is_empty() || mac.other_keys > 0 {
            found.sources.push(format!("macOS: {MAC_DOMAIN}"));
        }
        favorites.extend(mac.pinned.iter().filter_map(|p| clean_path(p)));
        if found.parent.is_none() {
            found.parent = mac
                .project_parent
                .as_deref()
                .and_then(clean_path)
                .filter(|p| p.is_dir());
        }
        other_options += mac.other_keys;
    }

    let base = newest.unwrap_or_else(|| crate::timefmt::now_secs().max(0) as u64);
    let favorite_set: HashSet<&PathBuf> = favorites.iter().collect();
    let recent_set: HashSet<&PathBuf> = recents.iter().collect();
    let mut seen = HashSet::new();
    let mut checks = 0;
    for path in recents.iter().chain(favorites.iter()) {
        if found.projects.len() >= MAX_PROJECTS || !seen.insert(path.clone()) {
            continue;
        }
        let exists = path.is_dir();
        let (profile, has_checks) = if exists {
            profile(&dirs_read, path)
        } else {
            (Profile::default(), false)
        };
        checks += usize::from(has_checks);
        let index = found.projects.len() as u64;
        found.projects.push(V1Project {
            exists,
            recent: recent_set.contains(path),
            favorite: favorite_set.contains(path),
            last_opened: base.saturating_sub(index),
            profile,
            path: path.clone(),
        });
    }

    for (what, count) in [
        (Left::UsageCache, usage),
        (Left::RtkSwitches, switches),
        (Left::ProjectChecks, checks),
        (Left::OtherOptions, other_options),
    ] {
        if count > 0 {
            found.left_out.push(LeftOut { what, count });
        }
    }
    found
}

// ---- Import -------------------------------------------------------------

/// The chosen projects, as this scan sees them now. A chosen project the
/// scan no longer finds means the list changed after the preview:
/// `migration.changed`, and nothing is imported.
pub fn selection(
    found: &Found,
    chosen: &[PathBuf],
    with_profiles: bool,
) -> crate::Result<Vec<ImportItem>> {
    chosen
        .iter()
        .map(|path| {
            let project = found
                .projects
                .iter()
                .find(|p| &p.path == path && p.exists)
                .ok_or_else(|| {
                    crate::CoreError::rule("migration.changed", path.display().to_string())
                })?;
            Ok(ImportItem {
                path: project.path.clone(),
                favorite: project.favorite,
                last_opened: project.last_opened,
                profile: if with_profiles {
                    project.profile.clone()
                } else {
                    Profile::default()
                },
            })
        })
        .collect()
}
