pub mod accounts;
pub mod agents;
pub mod integrations;
pub mod rtk_setup;
pub mod system;
pub mod token_economizer;

use serde::Serialize;

/// Error sent to the interface: a stable code to translate and a detail for
/// the diagnostics view.
#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: String,
    pub detail: String,
}

impl From<aiw_core::CoreError> for CommandError {
    fn from(error: aiw_core::CoreError) -> Self {
        Self {
            code: error.code().into(),
            detail: error.to_string(),
        }
    }
}

impl From<tauri::Error> for CommandError {
    fn from(error: tauri::Error) -> Self {
        Self {
            code: "internal".into(),
            detail: error.to_string(),
        }
    }
}
