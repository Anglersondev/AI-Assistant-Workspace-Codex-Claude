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
        .manage(commands::diagnostics::UpdateRuns::default())
        .invoke_handler(tauri::generate_handler![
            commands::system::app_info,
            commands::system::open_link,
            commands::system::probe_tools,
            commands::diagnostics::diagnostics_system,
            commands::diagnostics::codex_doctor,
            commands::diagnostics::claude_doctor,
            commands::diagnostics::diagnostics_report,
            commands::diagnostics::diagnostics_save,
            commands::diagnostics::data_reveal,
            commands::diagnostics::updates_check,
            commands::diagnostics::agent_update_start,
            commands::diagnostics::agent_update_finish,
            commands::migration::migration_available,
            commands::migration::migration_scan,
            commands::migration::migration_apply,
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
            commands::projects::projects_list,
            commands::projects::project_open,
            commands::projects::project_favorite,
            commands::projects::project_rename,
            commands::projects::project_profile,
            commands::projects::project_forget,
            commands::projects::project_reveal,
            commands::projects::project_overview,
            commands::projects::project_create_plan,
            commands::projects::project_create,
            commands::projects::project_organize_preview,
            commands::projects::project_organize_apply,
            commands::projects::project_audit,
            commands::projects::project_progress,
            commands::projects::project_checkpoint,
            commands::projects::project_compact,
            commands::projects::project_attach,
            commands::projects::project_add_skill,
            commands::projects::project_prompts,
            commands::projects::backup_zip_preview,
            commands::projects::backup_zip_create,
            commands::projects::restore_zip_preview,
            commands::projects::restore_zip,
            commands::git::git_status,
            commands::git::git_log,
            commands::git::git_branches,
            commands::git::git_diff,
            commands::git::git_show,
            commands::git::worktrees_list,
            commands::git::worktree_names,
            commands::git::worktree_create,
            commands::git::worktree_remove,
            commands::git::worktrees_prune_preview,
            commands::git::worktrees_prune,
            commands::git::worktrees_compare,
            commands::library::library_state,
            commands::library::library_favorite,
            commands::library::library_save,
            commands::library::library_remove,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Assistant Workspace");
}
