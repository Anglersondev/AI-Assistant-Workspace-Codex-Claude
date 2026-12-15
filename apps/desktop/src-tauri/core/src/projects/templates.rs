//! Text of new projects in the ten interface languages
//! (`resources/templates.json`, generated and reviewed with the code).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use super::Lang;

#[derive(Debug, Deserialize)]
pub struct Templates {
    pub gitignore: String,
    pub languages: HashMap<String, LangTemplates>,
}

#[derive(Debug, Deserialize)]
pub struct LangTemplates {
    pub agents_md: String,
    pub claude_md: String,
    pub progress_md: String,
    pub readme_md: String,
    pub legacy_note_name: String,
    pub legacy_note: String,
    pub kept_agents: String,
    pub checkpoint: CheckpointLabels,
    pub continue_prompt: String,
    pub review_prompt: String,
    pub skills: Vec<SkillTemplate>,
}

#[derive(Debug, Deserialize)]
pub struct CheckpointLabels {
    pub files: String,
    pub tests: String,
    pub decisions: String,
    pub open_issues: String,
    pub next: String,
    pub no_tests: String,
    pub earlier: String,
}

#[derive(Debug, Deserialize)]
pub struct SkillTemplate {
    /// Stable id: start, plan, continue, wrap_up, summary.
    pub id: String,
    pub name: String,
    pub description: String,
    pub body: String,
}

const SOURCE: &str = include_str!("../../resources/templates.json");

pub fn all() -> &'static Templates {
    static PARSED: OnceLock<Templates> = OnceLock::new();
    PARSED.get_or_init(|| serde_json::from_str(SOURCE).expect("templates.json is valid"))
}

pub fn for_lang(lang: Lang) -> &'static LangTemplates {
    let all = all();
    all.languages
        .get(lang.code())
        .or_else(|| all.languages.get("en"))
        .expect("English templates exist")
}

/// Replaces each `{key}` with its value. Unknown keys stay as written.
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = text.to_string();
    for (key, value) in values {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}
