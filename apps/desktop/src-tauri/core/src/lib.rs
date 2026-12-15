//! Core of AI Assistant Workspace.
//!
//! Every rule of the app lives here, free of Tauri and of any user interface,
//! so it can be tested on macOS, Windows and Linux with simulated tools.

pub mod accounts;
pub mod agents;
pub mod archive;
pub mod backup;
pub mod diagnostics;
pub mod error;
pub mod external_terminal;
pub mod fsx;
pub mod git;
pub mod integrations;
pub mod library;
pub mod links;
pub mod migration;
pub mod pathenv;
pub mod paths;
pub mod process;
pub mod projects;
pub mod releases;
pub mod secrets;
pub mod timefmt;
pub mod tools;
pub mod worktrees;

pub use error::{CoreError, Result};

/// Version of the core, shown in diagnostics.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
