//! The person's side of the prompt library: favourites and their own
//! prompts, in `library.json` in the app's data folder. The ready-made
//! prompts ship with the interface, in the ten languages.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::fsx;
use crate::timefmt;

const MAX_TITLE: usize = 120;
const MAX_CATEGORY: usize = 40;
const MAX_TEXT: usize = 60 * 1024;
const MAX_PROMPTS: usize = 500;
const MAX_FAVORITES: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserPrompt {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub category: String,
    pub text: String,
    pub updated: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptDraft {
    /// `None` adds a prompt; an id updates that one.
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub category: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryState {
    /// Ids of ready-made (`builtin:<key>`) or own (`user:<n>`) prompts.
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub prompts: Vec<UserPrompt>,
}

pub struct Library {
    file: PathBuf,
}

fn valid_id(id: &str) -> bool {
    let (kind, rest) = id.split_once(':').unwrap_or(("", ""));
    matches!(kind, "builtin" | "user")
        && !rest.is_empty()
        && rest.len() <= 64
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Library {
    pub fn new(file: PathBuf) -> Self {
        Library { file }
    }

    pub fn at_default() -> Result<Self> {
        Ok(Library::new(crate::paths::data_dir()?.join("library.json")))
    }

    pub fn state(&self) -> Result<LibraryState> {
        match fs::read(&self.file) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(LibraryState::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn write(&self, state: &LibraryState) -> Result<()> {
        fsx::write_atomic(&self.file, &serde_json::to_vec_pretty(state)?)
    }

    pub fn set_favorite(&self, id: &str, favorite: bool) -> Result<LibraryState> {
        let _changing = fsx::changing();
        if !valid_id(id) {
            return Err(CoreError::rule("library.invalid_id", id));
        }
        let mut state = self.state()?;
        state.favorites.retain(|f| f != id);
        if favorite {
            if state.favorites.len() >= MAX_FAVORITES {
                return Err(CoreError::rule("library.too_many", id));
            }
            state.favorites.push(id.to_string());
        }
        self.write(&state)?;
        Ok(state)
    }

    pub fn save(&self, draft: PromptDraft) -> Result<UserPrompt> {
        let _changing = fsx::changing();
        let title = draft.title.trim();
        let category = draft.category.trim();
        if title.is_empty() || title.chars().count() > MAX_TITLE || title.contains(char::is_control)
        {
            return Err(CoreError::rule("library.invalid_title", title));
        }
        if category.chars().count() > MAX_CATEGORY || category.contains(char::is_control) {
            return Err(CoreError::rule("library.invalid_category", category));
        }
        if draft.text.trim().is_empty() || draft.text.len() > MAX_TEXT {
            return Err(CoreError::rule("library.invalid_text", title));
        }
        let mut state = self.state()?;
        let now = timefmt::now_secs();
        let saved = match draft.id {
            Some(id) => {
                let prompt = state
                    .prompts
                    .iter_mut()
                    .find(|p| p.id == id)
                    .ok_or_else(|| CoreError::rule("library.not_found", id.clone()))?;
                prompt.title = title.into();
                prompt.category = category.into();
                prompt.text = draft.text;
                prompt.updated = now;
                prompt.clone()
            }
            None => {
                if state.prompts.len() >= MAX_PROMPTS {
                    return Err(CoreError::rule("library.too_many", title));
                }
                let next = state
                    .prompts
                    .iter()
                    .filter_map(|p| p.id.strip_prefix("user:")?.parse::<u64>().ok())
                    .max()
                    .unwrap_or(0)
                    + 1;
                let prompt = UserPrompt {
                    id: format!("user:{next}"),
                    title: title.into(),
                    category: category.into(),
                    text: draft.text,
                    updated: now,
                };
                state.prompts.push(prompt.clone());
                prompt
            }
        };
        self.write(&state)?;
        Ok(saved)
    }

    pub fn remove(&self, id: &str) -> Result<LibraryState> {
        let _changing = fsx::changing();
        let mut state = self.state()?;
        let before = state.prompts.len();
        state.prompts.retain(|p| p.id != id);
        if state.prompts.len() == before {
            return Err(CoreError::rule("library.not_found", id));
        }
        state.favorites.retain(|f| f != id);
        self.write(&state)?;
        Ok(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_prompts_and_favourites_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("library.json"));
        assert_eq!(library.state().unwrap(), LibraryState::default());
        let saved = library
            .save(PromptDraft {
                id: None,
                title: " Revisar SEO ".into(),
                category: "web".into(),
                text: "Revise o SEO.".into(),
            })
            .unwrap();
        assert_eq!(saved.id, "user:1");
        assert_eq!(saved.title, "Revisar SEO");
        library.set_favorite("user:1", true).unwrap();
        library.set_favorite("builtin:bug", true).unwrap();
        assert!(library.set_favorite("../x", true).is_err());
        let edited = library
            .save(PromptDraft {
                id: Some("user:1".into()),
                title: "SEO".into(),
                category: String::new(),
                text: "Novo texto".into(),
            })
            .unwrap();
        assert_eq!(edited.text, "Novo texto");
        let state = library.remove("user:1").unwrap();
        assert!(state.prompts.is_empty());
        assert_eq!(state.favorites, ["builtin:bug"]);
        assert!(
            library
                .save(PromptDraft {
                    id: None,
                    title: String::new(),
                    category: String::new(),
                    text: "x".into()
                })
                .is_err()
        );
    }

    /// Commands run on several threads: favourites marked at the same moment
    /// must all be there afterwards.
    #[test]
    fn changes_made_at_the_same_time_are_all_kept() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("library.json");
        std::thread::scope(|scope| {
            for n in 0..16 {
                let file = file.clone();
                scope.spawn(move || {
                    Library::new(file)
                        .set_favorite(&format!("builtin:p{n}"), true)
                        .unwrap();
                });
            }
        });
        assert_eq!(Library::new(file).state().unwrap().favorites.len(), 16);
    }
}
