pub mod accounts;
pub mod agents;
pub mod diagnostics;
pub mod git;
pub mod integrations;
pub mod library;
pub mod migration;
pub mod projects;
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
        // A rule's code is already in `code` and the interface words it in
        // the reader's language; the detail is only the thing refused.
        let detail = match &error {
            aiw_core::CoreError::Rule { detail, .. } => detail.clone(),
            other => other.to_string(),
        };
        Self {
            code: error.code().into(),
            detail,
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

#[cfg(test)]
mod tests {
    use super::CommandError;
    use aiw_core::CoreError;

    #[test]
    fn rule_errors_keep_code_and_detail_apart() {
        let error: CommandError = CoreError::rule("project.missing", "/a/b").into();
        assert_eq!(error.code, "project.missing");
        assert_eq!(error.detail, "/a/b");
        let other: CommandError = CoreError::NoTerminal.into();
        assert_eq!(other.code, "no_terminal");
        assert!(!other.detail.is_empty());
    }
}
