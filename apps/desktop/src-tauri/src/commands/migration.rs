//! Bringing over what version 1 remembered (`aiw_core::migration`): a
//! preview first, then only the projects the person ticked. Nothing is
//! written until `migration_apply`, and version 1's files are never changed.

use std::path::PathBuf;

use aiw_core::migration::{self, Found, Inputs, Places};
use aiw_core::projects::registry::{Imported, Registry};

use super::CommandError;

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work).await?
}

/// The macOS app's preferences, through Apple's `defaults` tool.
fn mac_defaults() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        migration::read_mac_defaults(std::path::Path::new("/usr/bin/defaults"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// A folder the person picked, or every place version 1 may have used.
fn inputs(dir: Option<PathBuf>) -> Result<Inputs, CommandError> {
    match dir {
        Some(dir) if dir.is_dir() => Ok(Inputs {
            state_dirs: vec![dir],
            mac_defaults: None,
        }),
        Some(dir) => Err(aiw_core::CoreError::rule(
            "migration.not_a_folder",
            dir.display().to_string(),
        )
        .into()),
        None => Ok(Inputs {
            state_dirs: migration::candidate_dirs(&Places::from_env())
                .into_iter()
                .filter(|d| d.is_dir())
                .collect(),
            mac_defaults: mac_defaults(),
        }),
    }
}

/// Whether version 1 left anything here. Only looks at file names (no
/// process is started), so the Overview can ask when it opens.
#[tauri::command]
pub async fn migration_available() -> Result<bool, CommandError> {
    blocking(|| {
        let places = Places::from_env();
        let in_state_dirs = !migration::present_dirs(&places).is_empty();
        #[cfg(target_os = "macos")]
        let in_mac_prefs = places.home.as_ref().is_some_and(|home| {
            home.join("Library/Preferences")
                .join(format!("{}.plist", migration::MAC_DOMAIN))
                .is_file()
        });
        #[cfg(not(target_os = "macos"))]
        let in_mac_prefs = false;
        Ok(in_state_dirs || in_mac_prefs)
    })
    .await
}

#[tauri::command]
pub async fn migration_scan(dir: Option<PathBuf>) -> Result<Found, CommandError> {
    blocking(move || Ok(migration::scan(&inputs(dir)?))).await
}

/// Reads again and imports the chosen projects, if the preview still holds.
#[tauri::command]
pub async fn migration_apply(
    dir: Option<PathBuf>,
    paths: Vec<PathBuf>,
    profiles: bool,
) -> Result<Imported, CommandError> {
    blocking(move || {
        let found = migration::scan(&inputs(dir)?);
        let items = migration::selection(&found, &paths, profiles)?;
        Ok(Registry::at_default()?.import(&items)?)
    })
    .await
}
