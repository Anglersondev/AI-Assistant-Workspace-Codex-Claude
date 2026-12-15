//! Folder names of a project, by language. Portuguese, Spanish and English
//! keep the names of version 1 (`lib/project-layouts.tsv`), so its projects
//! open as they are. The other seven languages use the English names: they
//! are plain ASCII, easy to type in any terminal (docs/decisoes.md, D-24).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::templates;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "ru")]
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 10] = [
        Lang::En,
        Lang::PtBr,
        Lang::Es,
        Lang::Fr,
        Lang::De,
        Lang::It,
        Lang::ZhCn,
        Lang::Ja,
        Lang::Ko,
        Lang::Ru,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::PtBr => "pt-BR",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::It => "it",
            Lang::ZhCn => "zh-CN",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    pub fn layout(self) -> &'static Layout {
        match self {
            Lang::PtBr => &PT,
            Lang::Es => &ES,
            _ => &EN,
        }
    }
}

/// Paths relative to the project root, always with `/`.
#[derive(Debug, PartialEq, Eq)]
pub struct Layout {
    pub progress: &'static str,
    pub docs: &'static str,
    pub attachments: &'static str,
    pub code: &'static str,
    /// Where organizing keeps the originals and compaction keeps old checkpoints.
    pub legacy: &'static str,
    /// Version 1 only: the instructions file that AGENTS.md pointed to.
    pub v1_instructions: &'static str,
    /// Version 1 only: the folder of ready-made requests.
    pub v1_prompts: &'static str,
    /// Version 1 request files, in the order of the skills
    /// (start, plan, continue, wrap-up, summary).
    pub v1_prompt_files: [&'static str; 5],
    /// Version 1 only: copies of the instructions file.
    pub v1_instruction_backups: &'static str,
}

const PT: Layout = Layout {
    progress: "DOCS/ANDAMENTO.md",
    docs: "DOCS",
    attachments: "ANEXOS",
    code: "CODIGO",
    legacy: "DOCS/LEGADO",
    v1_instructions: "INSTRUCOES/PROJETO.md",
    v1_prompts: "PROMPTS",
    v1_prompt_files: [
        "PROMPTS/COMECE-AQUI.md",
        "PROMPTS/PLANEJAR.md",
        "PROMPTS/CONTINUAR.md",
        "PROMPTS/ENCERRAR-SESSAO.md",
        "PROMPTS/RESUMO-RAPIDO.md",
    ],
    v1_instruction_backups: "DOCS/BACKUPS-INSTRUCOES",
};

const EN: Layout = Layout {
    progress: "DOCS/PROGRESS.md",
    docs: "DOCS",
    attachments: "ATTACHMENTS",
    code: "CODE",
    legacy: "DOCS/LEGACY",
    v1_instructions: "INSTRUCTIONS/PROJECT.md",
    v1_prompts: "PROMPTS",
    v1_prompt_files: [
        "PROMPTS/START-HERE.md",
        "PROMPTS/PLAN.md",
        "PROMPTS/CONTINUE.md",
        "PROMPTS/WRAP-UP.md",
        "PROMPTS/QUICK-SUMMARY.md",
    ],
    v1_instruction_backups: "DOCS/INSTRUCTION-BACKUPS",
};

const ES: Layout = Layout {
    progress: "DOCUMENTOS/PROGRESO.md",
    docs: "DOCUMENTOS",
    attachments: "ADJUNTOS",
    code: "CODIGO",
    legacy: "DOCUMENTOS/LEGADO",
    v1_instructions: "INSTRUCCIONES/PROYECTO.md",
    v1_prompts: "SOLICITUDES",
    v1_prompt_files: [
        "SOLICITUDES/EMPIEZA-AQUI.md",
        "SOLICITUDES/PLANIFICAR.md",
        "SOLICITUDES/CONTINUAR.md",
        "SOLICITUDES/CERRAR-SESION.md",
        "SOLICITUDES/RESUMEN-RAPIDO.md",
    ],
    v1_instruction_backups: "DOCUMENTOS/COPIAS-DE-INSTRUCCIONES",
};

fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

fn folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

fn top_folder(relative: &str) -> &str {
    relative.split('/').next().unwrap_or(relative)
}

/// The language of an existing project, as version 1 decided it: first by
/// files of a layout, then by its folders, otherwise `fallback`. Projects
/// with the English names are told apart by the title of the progress file.
pub fn detect(project: &Path, fallback: Lang) -> Lang {
    let families = [(Lang::PtBr, &PT), (Lang::Es, &ES), (Lang::En, &EN)];
    let by_files = families.iter().find(|(_, layout)| {
        regular(&project.join(layout.progress)) || regular(&project.join(layout.v1_instructions))
    });
    let by_folders = || {
        families.iter().find(|(_, layout)| {
            folder(&project.join(top_folder(layout.v1_instructions)))
                || folder(&project.join(layout.attachments))
        })
    };
    let Some((family, layout)) = by_files.or_else(by_folders) else {
        return fallback;
    };
    if *family != Lang::En {
        return *family;
    }
    if fallback.layout() == &EN && fallback != Lang::En {
        // The person's language shares these names; keep it unless the
        // progress file says otherwise.
        return title_language(&project.join(layout.progress)).unwrap_or(fallback);
    }
    title_language(&project.join(layout.progress)).unwrap_or(Lang::En)
}

/// Matches the first heading of a progress file with each template's title.
fn title_language(progress: &Path) -> Option<Lang> {
    let text = fs::read_to_string(progress).ok()?;
    let first = text.lines().find(|l| !l.trim().is_empty())?.trim();
    Lang::ALL
        .into_iter()
        .filter(|l| l.layout() == &EN)
        .find(|l| {
            templates::for_lang(*l)
                .progress_md
                .lines()
                .next()
                .is_some_and(|title| title.trim() == first)
        })
}
