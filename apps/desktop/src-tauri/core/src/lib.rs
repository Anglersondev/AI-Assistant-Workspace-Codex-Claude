//! Core of AI Assistant Workspace.
//!
//! Every rule of the app lives here, free of Tauri and of any user interface,
//! so it can be tested on macOS, Windows and Linux with simulated tools.

pub mod accounts;
pub mod agents;
pub mod backup;
pub mod error;
pub mod external_terminal;
pub mod fsx;
pub mod integrations;
pub mod links;
pub mod pathenv;
pub mod paths;
pub mod process;
pub mod tools;

pub use error::{CoreError, Result};

/// Version of the core, shown in diagnostics.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
