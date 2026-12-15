use std::io;

/// Errors carry a stable `code` so the interface can translate them.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("could not start {program}: {source}")]
    Spawn { program: String, source: io::Error },
    #[error("{program} did not finish within {seconds} s")]
    Timeout { program: String, seconds: f32 },
    #[error("refusing to write through a symbolic link: {0}")]
    SymlinkTarget(String),
    #[error("path has no parent folder: {0}")]
    NoParent(String),
    #[error("app data folder is not available on this system")]
    NoDataDir,
    #[error("not a regular file: {0}")]
    NotAFile(String),
    #[error("file is too large to be a configuration file: {0}")]
    TooLarge(String),
    #[error("no backup named {0}")]
    UnknownBackup(String),
    #[error("no terminal app was found on this system")]
    NoTerminal,
    #[error("{program} failed: {detail}")]
    Tool { program: String, detail: String },
    /// A request the app refuses on purpose (invalid name, unsafe path, a
    /// file that would be overwritten…). `code` is stable and translated by
    /// the interface; `detail` names the thing refused.
    #[error("{code}: {detail}")]
    Rule { code: &'static str, detail: String },
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl CoreError {
    pub fn code(&self) -> &'static str {
        match self {
            CoreError::Spawn { .. } => "spawn_failed",
            CoreError::Timeout { .. } => "timeout",
            CoreError::SymlinkTarget(_) => "symlink_target",
            CoreError::NoParent(_) => "no_parent",
            CoreError::NoDataDir => "no_data_dir",
            CoreError::NotAFile(_) => "not_a_file",
            CoreError::TooLarge(_) => "too_large",
            CoreError::UnknownBackup(_) => "unknown_backup",
            CoreError::NoTerminal => "no_terminal",
            CoreError::Tool { .. } => "tool_failed",
            CoreError::Rule { code, .. } => code,
            CoreError::Io(_) => "io",
            CoreError::Json(_) => "json",
        }
    }
}

impl CoreError {
    /// Shorthand for [`CoreError::Rule`].
    pub fn rule(code: &'static str, detail: impl Into<String>) -> Self {
        CoreError::Rule {
            code,
            detail: detail.into(),
        }
    }
}

pub type Result<T> = std::result::Result<T, CoreError>;
