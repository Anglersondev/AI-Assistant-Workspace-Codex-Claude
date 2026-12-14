//! Where the app keeps its own data.

use std::path::PathBuf;

use crate::error::{CoreError, Result};

/// Folder name under the platform data folder.
#[cfg(any(target_os = "macos", target_os = "windows"))]
const APP_FOLDER: &str = "AI Assistant Workspace";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const APP_FOLDER: &str = "ai-assistant-workspace";

/// Overrides the data folder. Used by tests and by people who keep the app's
/// data elsewhere; never needed in normal use.
pub const DATA_DIR_ENV: &str = "AIW_DATA_DIR";

/// The app's data folder:
/// macOS `~/Library/Application Support/AI Assistant Workspace`,
/// Linux `$XDG_DATA_HOME/ai-assistant-workspace`,
/// Windows `%APPDATA%\AI Assistant Workspace`.
pub fn data_dir() -> Result<PathBuf> {
    if let Some(custom) = std::env::var_os(DATA_DIR_ENV).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(custom));
    }
    dirs::data_dir()
        .map(|base| base.join(APP_FOLDER))
        .ok_or(CoreError::NoDataDir)
}

pub fn state_file() -> Result<PathBuf> {
    Ok(data_dir()?.join("state.json"))
}

/// Copies of configuration files taken before each change (`backup` module).
pub fn backups_dir() -> Result<PathBuf> {
    Ok(data_dir()?.join("backups"))
}

/// Short-lived scripts that open a session in Terminal on macOS
/// (`external_terminal`). Each one deletes itself when it runs.
pub fn launch_dir() -> Result<PathBuf> {
    Ok(data_dir()?.join("launch"))
}
