use aiw_core::tools::{self, Probe, Tool};
use serde::Serialize;

use super::CommandError;

#[derive(Debug, Serialize)]
pub struct AppInfo {
    pub version: &'static str,
    pub core_version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub data_dir: Option<String>,
    /// System language tags, most preferred first (for example `pt-BR`).
    pub locales: Vec<String>,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        core_version: aiw_core::VERSION,
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        data_dir: aiw_core::paths::data_dir()
            .ok()
            .map(|p| p.display().to_string()),
        locales: sys_locale::get_locales().collect(),
    }
}

/// Checks every tool in parallel, off the main thread.
#[tauri::command]
pub async fn probe_tools() -> Result<Vec<Probe>, CommandError> {
    let handles: Vec<_> = Tool::ALL
        .into_iter()
        .map(|tool| tauri::async_runtime::spawn_blocking(move || tools::probe(tool)))
        .collect();
    let mut probes = Vec::with_capacity(handles.len());
    for handle in handles {
        probes.push(handle.await?);
    }
    Ok(probes)
}

/// Opens one of the app's own links (site, donation) in the default browser.
#[tauri::command]
pub async fn open_link(link: aiw_core::links::Link) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || Ok(aiw_core::links::open(link)?)).await?
}
