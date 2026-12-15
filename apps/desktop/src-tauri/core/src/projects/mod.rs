//! Projects: the list the app remembers, new projects with the shared
//! structure of D-18, organizing an existing one, the context audit, the
//! progress file with its checkpoints, attachments and skills.
//!
//! Nothing here deletes a file of the project. Files are only created when
//! they do not exist; a file that must change is first copied to the legacy
//! folder (`organize`).

pub mod attachments;
pub mod context;
pub mod create;
pub mod detect;
pub mod layout;
pub mod names;
pub mod organize;
pub mod progress;
pub mod registry;
pub mod safe;
pub mod skills;
pub mod templates;

pub use layout::{Lang, Layout};
