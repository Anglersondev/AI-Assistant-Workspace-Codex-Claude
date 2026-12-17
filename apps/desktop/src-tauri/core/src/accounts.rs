//! Several accounts signed in at the same time, the way each CLI supports it:
//! one configuration folder per account, given to Claude Code as
//! `CLAUDE_CONFIG_DIR` and to Codex as `CODEX_HOME`.
//!
//! The app keeps only a name, a colour and the folders. The sign-in stays in
//! each CLI's own storage (the macOS Keychain entry Claude Code keys to the
//! folder, or the files inside the folder), and the app never reads it.
//! RTK 1.3.0 and TokenEconomizer resolve the same variables, so their hooks and
//! plugins follow each account too (`docs/integracoes.md`, section 6).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::error::{CoreError, Result};
use crate::fsx;

/// Colours an account can carry in the interface (macOS accent colours).
pub const COLORS: &[&str] = &[
    "blue", "purple", "pink", "red", "orange", "yellow", "green", "graphite",
];

const MAX_NAME: usize = 40;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub color: String,
    /// `CLAUDE_CONFIG_DIR` for this account; `None` leaves Claude Code on its
    /// default folder.
    #[serde(default)]
    pub claude_dir: Option<PathBuf>,
    /// `CODEX_HOME` for this account; `None` leaves Codex on its default folder.
    #[serde(default)]
    pub codex_dir: Option<PathBuf>,
}

impl Account {
    pub fn dir(&self, agent: Agent) -> Option<&Path> {
        match agent {
            Agent::Claude => self.claude_dir.as_deref(),
            Agent::Codex => self.codex_dir.as_deref(),
        }
    }

    /// Variables a session of `agent` gets for this account.
    pub fn env(&self, agent: Agent) -> Vec<(String, String)> {
        self.dir(agent)
            .map(|dir| {
                vec![(
                    env_name(agent).to_string(),
                    dir.to_string_lossy().into_owned(),
                )]
            })
            .unwrap_or_default()
    }
}

/// The variable each CLI reads for its configuration folder.
pub fn env_name(agent: Agent) -> &'static str {
    match agent {
        Agent::Claude => "CLAUDE_CONFIG_DIR",
        Agent::Codex => "CODEX_HOME",
    }
}

/// Each agent's folder when no account is chosen, resolved the way the CLI
/// and RTK resolve it: the variable when the app was started with it, else the
/// folder in the home folder.
pub fn default_dir(agent: Agent) -> Option<PathBuf> {
    let folder = match agent {
        Agent::Claude => ".claude",
        Agent::Codex => ".codex",
    };
    std::env::var_os(env_name(agent))
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(folder)))
}

/// Variables that make Claude Code use one credential whatever the folder
/// (the precedence list in Claude Code's authentication documentation).
/// Only the names are reported, never the values.
pub const CLAUDE_OVERRIDES: &[&str] = &[
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "CLAUDE_CODE_USE_FOUNDRY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_API_KEY",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "ANTHROPIC_PROFILE",
];

/// Workload Identity Federation: above a folder's login only when both are set.
const FEDERATION: [&str; 2] = ["ANTHROPIC_FEDERATION_RULE_ID", "ANTHROPIC_ORGANIZATION_ID"];

pub fn overriding_env() -> Vec<&'static str> {
    overriding_in(&|name| std::env::var_os(name).is_some_and(|v| !v.is_empty()))
}

fn overriding_in(is_set: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = CLAUDE_OVERRIDES
        .iter()
        .copied()
        .filter(|name| is_set(name))
        .collect();
    if FEDERATION.iter().all(|name| is_set(name)) {
        found.extend(FEDERATION);
    }
    found
}

/// What the person typed in the account form.
#[derive(Debug, Clone, Deserialize)]
pub struct AccountDraft {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub claude_dir: Option<PathBuf>,
    #[serde(default)]
    pub codex_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(tag = "code", content = "value", rename_all = "snake_case")]
pub enum AccountError {
    #[error("the account needs a name")]
    EmptyName,
    #[error("the name is longer than {MAX_NAME} characters")]
    NameTooLong,
    #[error("another account already has this name: {0}")]
    DuplicateName(String),
    #[error("unknown colour: {0}")]
    BadColor(String),
    #[error("the account needs a folder for at least one agent")]
    NoFolder,
    #[error("the folder must be a full path: {0}")]
    NotAbsolute(String),
    #[error("this is the agent's default folder, already used without an account: {0}")]
    DefaultFolder(String),
    #[error("another account already uses this folder: {0}")]
    FolderInUse(String),
    #[error("there is a file, not a folder, at: {0}")]
    NotAFolder(String),
    #[error("no account with id {0}")]
    NotFound(String),
}

impl AccountError {
    pub fn code(&self) -> &'static str {
        match self {
            AccountError::EmptyName => "account.empty_name",
            AccountError::NameTooLong => "account.name_too_long",
            AccountError::DuplicateName(_) => "account.duplicate_name",
            AccountError::BadColor(_) => "account.bad_color",
            AccountError::NoFolder => "account.no_folder",
            AccountError::NotAbsolute(_) => "account.not_absolute",
            AccountError::DefaultFolder(_) => "account.default_folder",
            AccountError::FolderInUse(_) => "account.folder_in_use",
            AccountError::NotAFolder(_) => "account.not_a_folder",
            AccountError::NotFound(_) => "account.not_found",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Account(#[from] AccountError),
    #[error(transparent)]
    Core(#[from] CoreError),
}

impl From<std::io::Error> for StoreError {
    fn from(error: std::io::Error) -> Self {
        StoreError::Core(CoreError::Io(error))
    }
}

impl StoreError {
    pub fn code(&self) -> &'static str {
        match self {
            StoreError::Account(e) => e.code(),
            StoreError::Core(e) => e.code(),
        }
    }
}

/// Lower-case letters, digits and dashes, for folder names.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        if out.len() >= 30 {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "account".into()
    } else {
        out
    }
}

/// Folders suggested for a new account: `~/.claude-<name>` and
/// `~/.codex-<name>`, the pattern Claude Code's documentation uses. A number
/// is added when another account already uses the folder.
pub fn suggest(home: &Path, name: &str, existing: &[Account]) -> (PathBuf, PathBuf) {
    let base = slug(name);
    let taken = |path: &Path| {
        existing
            .iter()
            .any(|a| a.claude_dir.as_deref() == Some(path) || a.codex_dir.as_deref() == Some(path))
    };
    for n in 1.. {
        let suffix = if n == 1 {
            base.clone()
        } else {
            format!("{base}-{n}")
        };
        let claude = home.join(format!(".claude-{suffix}"));
        let codex = home.join(format!(".codex-{suffix}"));
        if !taken(&claude) && !taken(&codex) {
            return (claude, codex);
        }
    }
    unreachable!()
}

/// `suggest` in the person's home folder.
pub fn suggest_in_home(name: &str, existing: &[Account]) -> Option<(PathBuf, PathBuf)> {
    dirs::home_dir().map(|home| suggest(&home, name, existing))
}

fn same_place(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// Checks a draft against the other accounts and each agent's default folder.
pub fn validate(
    draft: &AccountDraft,
    others: &[Account],
    defaults: &dyn Fn(Agent) -> Option<PathBuf>,
) -> std::result::Result<(), AccountError> {
    let name = draft.name.trim();
    if name.is_empty() {
        return Err(AccountError::EmptyName);
    }
    if name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(AccountError::NameTooLong);
    }
    if others
        .iter()
        .any(|a| a.name.trim().to_lowercase() == name.to_lowercase())
    {
        return Err(AccountError::DuplicateName(name.into()));
    }
    if !COLORS.contains(&draft.color.as_str()) {
        return Err(AccountError::BadColor(draft.color.clone()));
    }
    if draft.claude_dir.is_none() && draft.codex_dir.is_none() {
        return Err(AccountError::NoFolder);
    }
    for agent in [Agent::Claude, Agent::Codex] {
        let dir = match agent {
            Agent::Claude => draft.claude_dir.as_deref(),
            Agent::Codex => draft.codex_dir.as_deref(),
        };
        let Some(dir) = dir else { continue };
        let shown = dir.display().to_string();
        if !dir.is_absolute() {
            return Err(AccountError::NotAbsolute(shown));
        }
        if dir.exists() && !dir.is_dir() {
            return Err(AccountError::NotAFolder(shown));
        }
        if defaults(agent).is_some_and(|d| same_place(&d, dir)) {
            return Err(AccountError::DefaultFolder(shown));
        }
        let used = others.iter().any(|a| {
            [a.claude_dir.as_deref(), a.codex_dir.as_deref()]
                .into_iter()
                .flatten()
                .any(|other| same_place(other, dir))
        });
        if used {
            return Err(AccountError::FolderInUse(shown));
        }
    }
    Ok(())
}

/// Accounts saved in the app's data folder (`accounts.json`).
pub struct Store {
    file: PathBuf,
}

#[derive(Serialize, Deserialize, Default)]
struct StoreFile {
    #[serde(default)]
    accounts: Vec<Account>,
}

impl Store {
    pub fn new(file: PathBuf) -> Self {
        Store { file }
    }

    pub fn at_default() -> Result<Self> {
        Ok(Store::new(crate::paths::data_dir()?.join("accounts.json")))
    }

    /// Saved accounts. A missing file means none; a damaged file is an error,
    /// so it is never overwritten by an empty list.
    pub fn list(&self) -> Result<Vec<Account>> {
        match fs::read(&self.file) {
            Ok(bytes) => Ok(serde_json::from_slice::<StoreFile>(&bytes)?.accounts),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn get(&self, id: &str) -> std::result::Result<Account, StoreError> {
        self.list()?
            .into_iter()
            .find(|a| a.id == id)
            .ok_or_else(|| AccountError::NotFound(id.into()).into())
    }

    fn write(&self, accounts: Vec<Account>) -> Result<()> {
        let text = serde_json::to_vec_pretty(&StoreFile { accounts })?;
        fsx::write_atomic(&self.file, &text)
    }

    /// Creates or updates an account and creates its folders (private on
    /// Unix). Codex refuses a `CODEX_HOME` that does not exist.
    pub fn save(
        &self,
        draft: AccountDraft,
        defaults: &dyn Fn(Agent) -> Option<PathBuf>,
    ) -> std::result::Result<Account, StoreError> {
        let _changing = fsx::changing();
        let mut accounts = self.list()?;
        let position = match &draft.id {
            Some(id) => Some(
                accounts
                    .iter()
                    .position(|a| &a.id == id)
                    .ok_or_else(|| AccountError::NotFound(id.clone()))?,
            ),
            None => None,
        };
        let others: Vec<Account> = accounts
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != position)
            .map(|(_, a)| a.clone())
            .collect();
        validate(&draft, &others, defaults)?;
        for dir in [&draft.claude_dir, &draft.codex_dir].into_iter().flatten() {
            create_private(dir)?;
        }
        let account = Account {
            id: match position {
                Some(i) => accounts[i].id.clone(),
                None => new_id(&accounts),
            },
            name: draft.name.trim().to_string(),
            color: draft.color,
            claude_dir: draft.claude_dir,
            codex_dir: draft.codex_dir,
        };
        match position {
            Some(i) => accounts[i] = account.clone(),
            None => accounts.push(account.clone()),
        }
        self.write(accounts)?;
        Ok(account)
    }

    /// Forgets an account. Its folders, and the sign-in in them, stay where
    /// they are: signing out is a separate, explicit step.
    pub fn remove(&self, id: &str) -> std::result::Result<(), StoreError> {
        let _changing = fsx::changing();
        let mut accounts = self.list()?;
        let before = accounts.len();
        accounts.retain(|a| a.id != id);
        if accounts.len() == before {
            return Err(AccountError::NotFound(id.into()).into());
        }
        self.write(accounts)?;
        Ok(())
    }
}

/// Creates an account folder readable only by its owner, as saving the
/// account does. An existing folder is left as it is.
pub fn create_private(dir: &Path) -> std::io::Result<()> {
    if dir.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn new_id(existing: &[Account]) -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let mut n = stamp;
    loop {
        let id = format!("a{n:x}");
        if !existing.iter().any(|a| a.id == id) {
            return id;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(name: &str, claude: Option<&Path>, codex: Option<&Path>) -> AccountDraft {
        AccountDraft {
            id: None,
            name: name.into(),
            color: "blue".into(),
            claude_dir: claude.map(Path::to_path_buf),
            codex_dir: codex.map(Path::to_path_buf),
        }
    }

    #[test]
    fn slugs_keep_letters_and_digits() {
        assert_eq!(slug("Empresa Ação 2"), "empresa-acao-2");
        assert_eq!(slug("  ***  "), "account");
        assert_eq!(slug("Hotel / SPA"), "hotel-spa");
    }

    #[test]
    fn suggestions_follow_the_documented_pattern_and_skip_used_folders() {
        let home = Path::new("/home/p");
        let (claude, codex) = suggest(home, "Empresa A", &[]);
        assert_eq!(claude, Path::new("/home/p/.claude-empresa-a"));
        assert_eq!(codex, Path::new("/home/p/.codex-empresa-a"));
        let used = Account {
            id: "x".into(),
            name: "Other".into(),
            color: "red".into(),
            claude_dir: Some(claude),
            codex_dir: None,
        };
        let (claude, _) = suggest(home, "Empresa A", &[used]);
        assert_eq!(claude, Path::new("/home/p/.claude-empresa-a-2"));
    }

    #[test]
    fn store_creates_private_folders_and_refuses_conflicts() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let default_claude = home.join(".claude");
        fs::create_dir_all(&default_claude).unwrap();
        let defaults = {
            let default_claude = default_claude.clone();
            let home = home.to_path_buf();
            move |agent: Agent| match agent {
                Agent::Claude => Some(default_claude.clone()),
                Agent::Codex => Some(home.join(".codex")),
            }
        };
        let store = Store::new(home.join("data/accounts.json"));
        assert!(store.list().unwrap().is_empty());

        let a_claude = home.join(".claude-a");
        let a_codex = home.join(".codex-a");
        let a = store
            .save(
                draft("Empresa A", Some(&a_claude), Some(&a_codex)),
                &defaults,
            )
            .unwrap();
        assert!(a_claude.is_dir() && a_codex.is_dir());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&a_codex).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }
        assert_eq!(
            a.env(Agent::Claude),
            vec![(
                "CLAUDE_CONFIG_DIR".to_string(),
                a_claude.display().to_string()
            )]
        );

        let code = |r: std::result::Result<Account, StoreError>| r.unwrap_err().code();
        assert_eq!(
            code(store.save(draft("empresa a", Some(&home.join("x")), None), &defaults)),
            "account.duplicate_name"
        );
        assert_eq!(
            code(store.save(draft("B", Some(&a_claude), None), &defaults)),
            "account.folder_in_use"
        );
        assert_eq!(
            code(store.save(draft("B", Some(&default_claude), None), &defaults)),
            "account.default_folder"
        );
        assert_eq!(
            code(store.save(draft("B", Some(Path::new("rel/dir")), None), &defaults)),
            "account.not_absolute"
        );
        assert_eq!(
            code(store.save(draft("B", None, None), &defaults)),
            "account.no_folder"
        );
        let mut bad = draft("B", Some(&home.join(".claude-b")), None);
        bad.color = "teal".into();
        assert_eq!(code(store.save(bad, &defaults)), "account.bad_color");

        // Renaming keeps the id and may keep its own folders.
        let mut edit = draft("Empresa A2", Some(&a_claude), Some(&a_codex));
        edit.id = Some(a.id.clone());
        let renamed = store.save(edit, &defaults).unwrap();
        assert_eq!(renamed.id, a.id);
        assert_eq!(store.get(&a.id).unwrap().name, "Empresa A2");

        // Removing forgets the account and leaves the folders (and sign-in).
        store.remove(&a.id).unwrap();
        assert!(store.list().unwrap().is_empty());
        assert!(a_claude.is_dir());
        assert_eq!(store.remove(&a.id).unwrap_err().code(), "account.not_found");
    }

    #[test]
    fn a_damaged_file_is_an_error_not_an_empty_list() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("accounts.json");
        fs::write(&file, b"{not json").unwrap();
        let store = Store::new(file.clone());
        assert!(store.list().is_err());
        let defaults = |_: Agent| None;
        assert!(
            store
                .save(draft("A", Some(&tmp.path().join("c")), None), &defaults)
                .is_err()
        );
        assert_eq!(fs::read(&file).unwrap(), b"{not json");
    }

    #[test]
    fn overriding_variables_follow_the_documented_precedence() {
        let set = |names: &'static [&'static str]| move |name: &str| names.contains(&name);
        assert!(overriding_in(&set(&[])).is_empty());
        assert_eq!(
            overriding_in(&set(&["ANTHROPIC_API_KEY", "PATH"])),
            ["ANTHROPIC_API_KEY"]
        );
        assert_eq!(
            overriding_in(&set(&["ANTHROPIC_PROFILE"])),
            ["ANTHROPIC_PROFILE"]
        );
        // One federation variable alone changes nothing; both together do.
        assert!(overriding_in(&set(&["ANTHROPIC_FEDERATION_RULE_ID"])).is_empty());
        assert_eq!(
            overriding_in(&set(&[
                "ANTHROPIC_FEDERATION_RULE_ID",
                "ANTHROPIC_ORGANIZATION_ID"
            ])),
            ["ANTHROPIC_FEDERATION_RULE_ID", "ANTHROPIC_ORGANIZATION_ID"]
        );
    }
}
