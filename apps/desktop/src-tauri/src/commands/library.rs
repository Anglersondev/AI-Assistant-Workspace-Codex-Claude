//! The person's favourites and own prompts.

use aiw_core::library::{Library, LibraryState, PromptDraft, UserPrompt};

use super::CommandError;

#[tauri::command]
pub async fn library_state() -> Result<LibraryState, CommandError> {
    tauri::async_runtime::spawn_blocking(|| Ok(Library::at_default()?.state()?)).await?
}

#[tauri::command]
pub async fn library_favorite(id: String, favorite: bool) -> Result<LibraryState, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(Library::at_default()?.set_favorite(&id, favorite)?)
    })
    .await?
}

#[tauri::command]
pub async fn library_save(draft: PromptDraft) -> Result<UserPrompt, CommandError> {
    tauri::async_runtime::spawn_blocking(move || Ok(Library::at_default()?.save(draft)?)).await?
}

#[tauri::command]
pub async fn library_remove(id: String) -> Result<LibraryState, CommandError> {
    tauri::async_runtime::spawn_blocking(move || Ok(Library::at_default()?.remove(&id)?)).await?
}
