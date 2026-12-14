//! Tauri shell of AI Assistant Workspace. Rules live in `aiw_core`; this crate
//! registers commands, the window and the pseudo-terminals.

mod commands;
mod terminal;

use std::sync::Arc;

pub fn run() {
    // Apps opened from Finder or a launcher get a minimal PATH. Fix it once,
    // before any thread exists, so every later lookup and child process sees it.
    if let Some(path) = aiw_core::pathenv::resolve() {
        // SAFETY: called at start-up, before Tauri or any other thread runs.
        unsafe { std::env::set_var("PATH", path) };
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::agents::CapabilityCache::default())
        .manage(Arc::new(terminal::Terminals::default()))
        .manage(commands::integrations::Plans::default())
        .manage(commands::rtk_setup::SetupRuns::default())
        .manage(commands::token_economizer::TePlans::default())
        .invoke_handler(tauri::generate_handler![
            commands::system::app_info,
            commands::system::open_link,
            commands::system::probe_tools,
            commands::accounts::accounts_view,
            commands::accounts::accounts_suggest,
            commands::accounts::accounts_save,
            commands::accounts::accounts_remove,
            commands::accounts::account_login_start,
            commands::agents::agents_auth,
            commands::agents::agent_capabilities,
            commands::agents::plan_session,
            commands::agents::start_session,
            commands::agents::terminal_write,
            commands::agents::terminal_resize,
            commands::agents::terminal_close,
            commands::agents::external_terminal,
            commands::agents::open_in_system_terminal,
            commands::agents::terminal_profiles,
            commands::integrations::rtk_status,
            commands::integrations::rtk_plan,
            commands::integrations::rtk_apply,
            commands::integrations::rtk_cancel,
            commands::integrations::backups_list,
            commands::integrations::backup_restore,
            commands::rtk_setup::rtk_setup_view,
            commands::rtk_setup::rtk_check_update,
            commands::rtk_setup::rtk_setup_start,
            commands::rtk_setup::rtk_setup_finish,
            commands::token_economizer::te_view,
            commands::token_economizer::te_project,
            commands::token_economizer::te_set_config,
            commands::token_economizer::te_check_update,
            commands::token_economizer::te_plan,
            commands::token_economizer::te_step_start,
            commands::token_economizer::te_finish,
            commands::token_economizer::te_discard,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Assistant Workspace");
}
