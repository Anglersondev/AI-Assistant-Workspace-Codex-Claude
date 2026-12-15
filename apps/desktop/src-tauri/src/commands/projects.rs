//! Projects: the list, creating and organizing, the context audit, the
//! progress file, attachments, skills and ZIP backups. Every call runs off
//! the main thread; the rules are in `aiw_core::projects` and `archive`.

use std::path::{Path, PathBuf};

use aiw_core::archive::{self, BackupDone, BackupPreview, RestorePreview};
use aiw_core::projects::attachments::{self, Attached};
use aiw_core::projects::context::{self, Audit};
use aiw_core::projects::create::{self, CreatePlan, CreateRequest, Created, Structure};
use aiw_core::projects::detect::{self, Detected};
use aiw_core::projects::organize::{self, Applied, Preview};
use aiw_core::projects::progress::{self, Checkpoint, ProgressView};
use aiw_core::projects::registry::{Entry, Listed, Profile, Registry};
use aiw_core::projects::skills::{self, SkillDraft, SkillInfo};
use aiw_core::projects::{Lang, layout, templates};
use aiw_core::tools::{self, Tool};
use serde::Serialize;

use super::CommandError;

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work).await?
}

/// The project folder as the registry stores it.
fn folder(path: &Path) -> Result<PathBuf, CommandError> {
    Ok(aiw_core::projects::registry::canonical_folder(path)?)
}

#[tauri::command]
pub async fn projects_list() -> Result<Vec<Listed>, CommandError> {
    blocking(|| Ok(Registry::at_default()?.list()?)).await
}

#[tauri::command]
pub async fn project_open(path: PathBuf) -> Result<Entry, CommandError> {
    blocking(move || Ok(Registry::at_default()?.open(&path)?)).await
}

#[tauri::command]
pub async fn project_favorite(path: PathBuf, favorite: bool) -> Result<Entry, CommandError> {
    blocking(move || Ok(Registry::at_default()?.set_favorite(&path, favorite)?)).await
}

#[tauri::command]
pub async fn project_rename(path: PathBuf, name: String) -> Result<Entry, CommandError> {
    blocking(move || Ok(Registry::at_default()?.rename(&path, &name)?)).await
}

#[tauri::command]
pub async fn project_profile(path: PathBuf, profile: Profile) -> Result<Entry, CommandError> {
    blocking(move || Ok(Registry::at_default()?.set_profile(&path, profile)?)).await
}

/// Removes the project from the list; its folder is not touched.
#[tauri::command]
pub async fn project_forget(path: PathBuf) -> Result<(), CommandError> {
    blocking(move || Ok(Registry::at_default()?.forget(&path)?)).await
}

#[tauri::command]
pub async fn project_reveal(path: PathBuf) -> Result<(), CommandError> {
    blocking(move || Ok(aiw_core::links::reveal(&path)?)).await
}

#[derive(Serialize)]
pub struct LayoutView {
    pub progress: &'static str,
    pub docs: &'static str,
    pub attachments: &'static str,
    pub code: &'static str,
    pub legacy: &'static str,
}

#[derive(Serialize)]
pub struct Overview {
    pub path: PathBuf,
    pub language: Lang,
    pub layout: LayoutView,
    pub agents_md: bool,
    pub claude_md: bool,
    pub progress: bool,
    /// Version 1's instructions file is still in use.
    pub v1: bool,
    pub skills: Vec<SkillInfo>,
    pub detected: Detected,
    pub git_root: Option<PathBuf>,
}

#[tauri::command]
pub async fn project_overview(path: PathBuf, language: Lang) -> Result<Overview, CommandError> {
    blocking(move || {
        let path = folder(&path)?;
        let lang = layout::detect(&path, language);
        let l = lang.layout();
        let is_file = |name: &str| aiw_core::projects::safe::is_file(&path, name);
        let git_root = match tools::locate(Tool::Git) {
            Some(git) => aiw_core::git::root(&git, &path)?,
            None => None,
        };
        Ok(Overview {
            language: lang,
            layout: LayoutView {
                progress: l.progress,
                docs: l.docs,
                attachments: l.attachments,
                code: l.code,
                legacy: l.legacy,
            },
            agents_md: is_file("AGENTS.md"),
            claude_md: is_file("CLAUDE.md"),
            progress: is_file(l.progress),
            v1: is_file(l.v1_instructions),
            skills: skills::list(&path),
            detected: detect::detect_project(&path, l.code),
            git_root,
            path,
        })
    })
    .await
}

#[tauri::command]
pub async fn project_create_plan(request: CreateRequest) -> Result<CreatePlan, CommandError> {
    blocking(move || Ok(create::plan(&request)?)).await
}

/// Creates the project and adds it to the list, remembering its language.
#[tauri::command]
pub async fn project_create(request: CreateRequest) -> Result<Created, CommandError> {
    blocking(move || {
        let git = if request.git_init {
            tools::locate(Tool::Git)
        } else {
            None
        };
        let created = create::create(&request, git.as_deref())?;
        let registry = Registry::at_default()?;
        let entry = registry.open(&created.plan.target)?;
        let profile = Profile {
            language: Some(request.language),
            agent: request.group,
            ..entry.profile
        };
        registry.set_profile(&entry.path, profile)?;
        Ok(created)
    })
    .await
}

#[tauri::command]
pub async fn project_organize_preview(
    path: PathBuf,
    language: Lang,
    structure: Structure,
) -> Result<Preview, CommandError> {
    blocking(move || Ok(organize::preview(&folder(&path)?, language, structure)?)).await
}

#[tauri::command]
pub async fn project_organize_apply(
    path: PathBuf,
    language: Lang,
    structure: Structure,
    token: String,
) -> Result<Applied, CommandError> {
    blocking(move || {
        Ok(organize::apply(
            &folder(&path)?,
            language,
            structure,
            &token,
        )?)
    })
    .await
}

#[tauri::command]
pub async fn project_audit(path: PathBuf, language: Lang) -> Result<Audit, CommandError> {
    blocking(move || Ok(context::audit(&folder(&path)?, language)?)).await
}

#[tauri::command]
pub async fn project_progress(path: PathBuf, language: Lang) -> Result<ProgressView, CommandError> {
    blocking(move || Ok(progress::read(&folder(&path)?, language)?)).await
}

#[tauri::command]
pub async fn project_checkpoint(
    path: PathBuf,
    language: Lang,
    checkpoint: Checkpoint,
) -> Result<String, CommandError> {
    blocking(move || Ok(progress::append(&folder(&path)?, language, &checkpoint)?)).await
}

#[tauri::command]
pub async fn project_compact(
    path: PathBuf,
    language: Lang,
) -> Result<Option<String>, CommandError> {
    blocking(move || Ok(progress::compact(&folder(&path)?, language)?)).await
}

#[tauri::command]
pub async fn project_attach(
    path: PathBuf,
    language: Lang,
    files: Vec<PathBuf>,
) -> Result<Vec<Attached>, CommandError> {
    blocking(move || Ok(attachments::attach(&folder(&path)?, language, &files)?)).await
}

#[tauri::command]
pub async fn project_add_skill(
    path: PathBuf,
    draft: SkillDraft,
) -> Result<Vec<String>, CommandError> {
    blocking(move || Ok(skills::add(&folder(&path)?, &draft)?)).await
}

/// The first messages of "Continue" and "Request review", in the project's
/// language, with its progress file filled in.
#[derive(Serialize)]
pub struct Prompts {
    pub language: Lang,
    pub continue_prompt: String,
    pub review_prompt: String,
}

#[tauri::command]
pub async fn project_prompts(path: PathBuf, language: Lang) -> Result<Prompts, CommandError> {
    blocking(move || {
        let path = folder(&path)?;
        let lang = layout::detect(&path, language);
        let t = templates::for_lang(lang);
        let values = [("progress", lang.layout().progress)];
        Ok(Prompts {
            language: lang,
            continue_prompt: templates::fill(&t.continue_prompt, &values),
            review_prompt: templates::fill(&t.review_prompt, &values),
        })
    })
    .await
}

#[tauri::command]
pub async fn backup_zip_preview(path: PathBuf) -> Result<BackupPreview, CommandError> {
    blocking(move || Ok(archive::backup_preview(&folder(&path)?)?)).await
}

#[tauri::command]
pub async fn backup_zip_create(
    path: PathBuf,
    destination: PathBuf,
    token: String,
    leave_out: Vec<String>,
) -> Result<BackupDone, CommandError> {
    blocking(move || {
        Ok(archive::backup_create(
            &folder(&path)?,
            &destination,
            &token,
            &leave_out,
        )?)
    })
    .await
}

#[tauri::command]
pub async fn restore_zip_preview(zip: PathBuf) -> Result<RestorePreview, CommandError> {
    blocking(move || Ok(archive::restore_preview(&zip)?)).await
}

#[tauri::command]
pub async fn restore_zip(zip: PathBuf, destination: PathBuf) -> Result<PathBuf, CommandError> {
    blocking(move || Ok(archive::restore(&zip, &destination)?)).await
}
