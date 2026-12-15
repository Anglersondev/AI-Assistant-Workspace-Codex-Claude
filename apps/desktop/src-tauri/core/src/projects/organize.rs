//! Brings an existing project to the structure of D-18 without losing
//! anything: a preview first, then the same plan applied only if the project
//! did not change in between.
//!
//! Every file that is rewritten is first copied, byte for byte, into a new
//! folder under the layout's legacy folder; files whose content moved into
//! the new structure (version 1's instructions and requests) are moved there
//! unchanged. Nothing is deleted. Version 1 refused to organize a project
//! with `AGENTS.override.md`, `CLAUDE.local.md` or linked folders, and so
//! does this.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::agents::Agent;
use crate::error::{CoreError, Result};
use crate::fsx;
use crate::timefmt;

use super::create::{Structure, standard_skills, template_values};
use super::skills::{self, SkillDraft};
use super::templates;
use super::{Lang, Layout, layout, names, safe};

const MAX_TEXT: u64 = 1024 * 1024;
const V1_MARKER: &str = "<!-- assistente-ia: instrucoes-do-projeto -->";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Blocker {
    pub code: &'static str,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// A new file from the language's template.
    Create {
        path: String,
    },
    /// A new file whose text comes from another file of the project.
    CreateFrom {
        path: String,
        from: String,
    },
    /// The original is copied to the legacy folder, then the file is rewritten.
    Rewrite {
        path: String,
        reason: &'static str,
    },
    /// Moved, unchanged, to the legacy folder.
    Move {
        path: String,
    },
    CreateFolder {
        path: String,
    },
    /// A skill for the agents that do not have it yet.
    Skill {
        name: String,
        from: Option<String>,
        agents: Vec<Agent>,
    },
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Preview {
    pub language: Lang,
    /// The project uses version 1's instructions file.
    pub v1: bool,
    pub blockers: Vec<Blocker>,
    pub actions: Vec<Action>,
    /// Where the originals will go (a dated folder is created inside).
    pub legacy: String,
    /// Fingerprint of the project's relevant files; `apply` needs the same.
    pub token: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Applied {
    /// The dated folder holding the originals, if anything was kept.
    pub legacy_folder: Option<String>,
    pub actions: usize,
}

enum Write {
    New(String, String),
    Replace(String, String),
}

struct Plan {
    preview: Preview,
    backups: Vec<String>,
    moves: Vec<String>,
    folders: Vec<String>,
    writes: Vec<Write>,
    skills: Vec<(SkillDraft, Vec<Agent>)>,
    /// A folder emptied by a move, removed only if it is empty afterwards.
    emptied: Option<String>,
}

/// FNV-1a, enough to notice that something changed between two calls.
struct Fingerprint(u64);

impl Fingerprint {
    fn new() -> Self {
        Fingerprint(0xcbf2_9ce4_8422_2325)
    }
    fn add(&mut self, bytes: &[u8]) {
        for b in bytes.iter().chain([0xffu8].iter()) {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn text(&self) -> String {
        format!("{:016x}", self.0)
    }
}

fn read_text(project: &Path, relative: &str) -> Result<Option<String>> {
    Ok(safe::read_limited(project, relative, MAX_TEXT)?
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
}

fn lexists(project: &Path, relative: &str) -> bool {
    fs::symlink_metadata(project.join(relative)).is_ok()
}

/// Lines version 1 generated in `AGENTS.md` and `CLAUDE.md`
/// (`instruction_entry` in `lib/projects.sh`), for the project's layout.
fn v1_stub_lines(layout: &Layout) -> BTreeSet<String> {
    let instructions = layout.v1_instructions;
    let rules = instructions.split('/').next().unwrap_or(instructions);
    let prompts = layout.v1_prompts;
    let docs = layout.docs;
    let attachments = layout.attachments;
    [
        V1_MARKER.to_string(),
        format!("@{instructions}"),
        format!("Antes de trabalhar, leia e siga {instructions}, relativo à raiz deste projeto."),
        format!("Before working, read and follow {instructions} relative to this project root."),
        format!("Lee {instructions} antes de trabajar en este proyecto."),
        format!("Consulte {rules}/, {docs}/ e {attachments}/ quando forem relevantes."),
        format!("Consult {rules}/, {docs}/, and {attachments}/ when relevant."),
        "Consulta las solicitudes y los documentos cuando sean pertinentes.".to_string(),
        format!(
            "{prompts}/ contém pedidos reutilizáveis. Execute o pedido escolhido pelo usuário."
        ),
        format!("{prompts}/ contains reusable requests. Run the request selected by the user."),
    ]
    .into_iter()
    .collect()
}

fn is_v1_title(line: &str) -> bool {
    line.starts_with("# ") && (line.ends_with(" — codex") || line.ends_with(" — claude"))
}

/// The lines a person wrote, without version 1's generated ones.
fn own_text(text: &str, stub: &BTreeSet<String>) -> String {
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| {
            let t = l.trim();
            !(stub.contains(t) || is_v1_title(t))
        })
        .collect();
    kept.join("\n").trim().to_string()
}

/// A line that is only an import, such as `@docs/rules.md`.
fn import_line(line: &str) -> bool {
    let t = line.trim();
    t.len() > 1 && t.starts_with('@') && !t.contains(char::is_whitespace)
}

fn imports_agents(text: &str) -> bool {
    text.lines()
        .any(|l| matches!(l.trim(), "@AGENTS.md" | "@./AGENTS.md"))
}

/// A request file of version 1 as a skill body. Version 1's files point at
/// its instructions file, which moves to the legacy folder; the same text
/// now lives in AGENTS.md, so the reference follows it. The original file is
/// kept unchanged in the legacy folder.
fn retarget(text: &str, v1_instructions: &str) -> String {
    text.trim_end().replace(v1_instructions, "AGENTS.md")
}

/// The first meaningful line of a request file, as its skill description.
fn description_of(text: &str) -> String {
    let line = text
        .lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let mut out: String = line.chars().take(200).collect();
    if out.is_empty() {
        out = "—".into();
    }
    out
}

fn build(project: &Path, fallback: Lang, structure: Structure) -> Result<Plan> {
    let lang = layout::detect(project, fallback);
    let layout = lang.layout();
    let t = templates::for_lang(lang);
    let project_name = project
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let values = template_values(layout, &project_name);
    let mut print = Fingerprint::new();
    print.add(lang.code().as_bytes());
    print.add(if structure == Structure::Organized {
        b"o"
    } else {
        b"e"
    });

    let mut plan = Plan {
        preview: Preview {
            language: lang,
            v1: false,
            blockers: Vec::new(),
            actions: Vec::new(),
            legacy: layout.legacy.to_string(),
            token: String::new(),
        },
        backups: Vec::new(),
        moves: Vec::new(),
        folders: Vec::new(),
        writes: Vec::new(),
        skills: Vec::new(),
        emptied: None,
    };

    // Version 1's refusals, and any path that is a link.
    for name in ["AGENTS.override.md", "CLAUDE.local.md"] {
        if lexists(project, name) {
            plan.preview.blockers.push(Blocker {
                code: "organize.override_file",
                path: name.into(),
            });
        }
    }
    let watched = [
        ".claude",
        ".agents",
        "AGENTS.md",
        "CLAUDE.md",
        "README.md",
        ".gitignore",
        layout.docs,
        layout.progress,
        layout.legacy,
        layout.attachments,
        layout.code,
        layout.v1_instructions,
        layout.v1_prompts,
    ];
    for path in watched {
        if safe::join(project, path).is_err() {
            plan.preview.blockers.push(Blocker {
                code: "organize.link",
                path: path.into(),
            });
        }
    }
    for path in [
        "AGENTS.md",
        "CLAUDE.md",
        layout.progress,
        layout.v1_instructions,
    ] {
        if lexists(project, path)
            && !safe::is_file(project, path)
            && safe::join(project, path).is_ok()
        {
            plan.preview.blockers.push(Blocker {
                code: "organize.not_a_file",
                path: path.into(),
            });
        }
    }
    if !plan.preview.blockers.is_empty() {
        plan.preview.token = print.text();
        return Ok(plan);
    }

    let agents = read_text(project, "AGENTS.md")?;
    let claude = read_text(project, "CLAUDE.md")?;
    let v1 = read_text(project, layout.v1_instructions)?;
    for text in [&agents, &claude, &v1] {
        print.add(text.as_deref().unwrap_or("\u{0}absent").as_bytes());
    }
    let stub = v1_stub_lines(layout);
    plan.preview.v1 = v1.is_some();

    // AGENTS.md: the shared instructions.
    let mut agents_from_claude = false;
    if let Some(v1_text) = &v1 {
        let mut text = v1_text.trim_end().to_string();
        let own = agents
            .as_deref()
            .map(|a| own_text(a, &stub))
            .unwrap_or_default();
        if !own.is_empty() {
            text.push_str(&format!("\n\n{}\n\n{own}", t.kept_agents));
        }
        text.push('\n');
        if agents.is_some() {
            plan.backups.push("AGENTS.md".into());
            plan.writes.push(Write::Replace("AGENTS.md".into(), text));
            plan.preview.actions.push(Action::Rewrite {
                path: "AGENTS.md".into(),
                reason: "agents_from_v1",
            });
        } else {
            plan.writes.push(Write::New("AGENTS.md".into(), text));
            plan.preview.actions.push(Action::CreateFrom {
                path: "AGENTS.md".into(),
                from: layout.v1_instructions.into(),
            });
        }
        plan.moves.push(layout.v1_instructions.into());
        plan.emptied = layout.v1_instructions.split('/').next().map(str::to_string);
    } else if agents.is_none() {
        let shared = claude
            .as_deref()
            .map(|c| {
                let lines: Vec<&str> = c.lines().filter(|l| !import_line(l)).collect();
                own_text(&lines.join("\n"), &stub)
            })
            .unwrap_or_default();
        if !shared.is_empty() {
            agents_from_claude = true;
            plan.writes
                .push(Write::New("AGENTS.md".into(), format!("{shared}\n")));
            plan.preview.actions.push(Action::CreateFrom {
                path: "AGENTS.md".into(),
                from: "CLAUDE.md".into(),
            });
        } else {
            plan.writes.push(Write::New(
                "AGENTS.md".into(),
                templates::fill(&t.agents_md, &values),
            ));
            plan.preview.actions.push(Action::Create {
                path: "AGENTS.md".into(),
            });
        }
    }

    // CLAUDE.md: imports AGENTS.md, then only what is Claude Code's own.
    match &claude {
        Some(text) if imports_agents(text) => {}
        Some(text) => {
            let kept = if agents_from_claude {
                text.lines()
                    .filter(|l| import_line(l) && !stub.contains(l.trim()))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                own_text(text, &stub)
            };
            let mut new_text = t.claude_md.trim_end().to_string();
            if !kept.trim().is_empty() {
                new_text.push_str("\n\n");
                new_text.push_str(kept.trim());
            }
            new_text.push('\n');
            plan.backups.push("CLAUDE.md".into());
            plan.writes
                .push(Write::Replace("CLAUDE.md".into(), new_text));
            plan.preview.actions.push(Action::Rewrite {
                path: "CLAUDE.md".into(),
                reason: "claude_imports_agents",
            });
        }
        None => {
            plan.writes
                .push(Write::New("CLAUDE.md".into(), t.claude_md.clone()));
            plan.preview.actions.push(Action::Create {
                path: "CLAUDE.md".into(),
            });
        }
    }

    // The progress file.
    if !safe::is_file(project, layout.progress) {
        plan.writes.push(Write::New(
            layout.progress.into(),
            templates::fill(&t.progress_md, &values),
        ));
        plan.preview.actions.push(Action::Create {
            path: layout.progress.into(),
        });
    }

    // Skills: the five standard ones (from version 1's request files when
    // they exist, since the person may have edited them), then any other
    // request file of version 1.
    let mut planned: BTreeSet<String> = BTreeSet::new();
    let v1_prompts_dir =
        v1.is_some() && safe::join(project, layout.v1_prompts).is_ok_and(|p| p.is_dir());
    for (index, mut draft) in standard_skills(lang, &project_name).into_iter().enumerate() {
        let source = layout.v1_prompt_files[index];
        let mut from = None;
        if v1_prompts_dir && let Some(text) = read_text(project, source)? {
            print.add(text.as_bytes());
            if !text.trim().is_empty() {
                draft.body = retarget(&text, layout.v1_instructions);
                from = Some(source.to_string());
            }
        }
        add_skill(project, &mut plan, &mut planned, draft, from);
    }
    if v1_prompts_dir {
        let dir = safe::join(project, layout.v1_prompts)?;
        let mut extra: Vec<String> = fs::read_dir(&dir)?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        extra.sort();
        for file in extra {
            let relative = format!("{}/{file}", layout.v1_prompts);
            print.add(relative.as_bytes());
            if layout.v1_prompt_files.contains(&relative.as_str())
                || !file.to_ascii_lowercase().ends_with(".md")
                || !safe::is_file(project, &relative)
            {
                continue;
            }
            let Some(text) = read_text(project, &relative)? else {
                continue;
            };
            print.add(text.as_bytes());
            let stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(&file);
            let name = names::skill_slug(stem);
            if !names::valid_skill_name(&name) || planned.contains(&name) || text.trim().is_empty()
            {
                continue;
            }
            let draft = SkillDraft {
                name,
                description: description_of(&text),
                body: retarget(&text, layout.v1_instructions),
            };
            add_skill(project, &mut plan, &mut planned, draft, Some(relative));
        }
        plan.moves.push(layout.v1_prompts.into());
    }

    // Version 1's organized layout.
    if structure == Structure::Organized {
        for folder in [layout.attachments, layout.code, layout.legacy] {
            if !lexists(project, folder) {
                plan.folders.push(folder.into());
                plan.preview.actions.push(Action::CreateFolder {
                    path: folder.into(),
                });
            }
        }
        if !lexists(project, "README.md") {
            plan.writes.push(Write::New(
                "README.md".into(),
                templates::fill(&t.readme_md, &values),
            ));
            plan.preview.actions.push(Action::Create {
                path: "README.md".into(),
            });
        }
        if !lexists(project, ".gitignore") {
            plan.writes.push(Write::New(
                ".gitignore".into(),
                templates::fill(&templates::all().gitignore, &values),
            ));
            plan.preview.actions.push(Action::Create {
                path: ".gitignore".into(),
            });
        }
    }

    for path in &plan.moves {
        plan.preview
            .actions
            .push(Action::Move { path: path.clone() });
    }
    for action in &plan.preview.actions {
        print.add(serde_json::to_string(action).unwrap_or_default().as_bytes());
    }
    plan.preview.token = print.text();
    Ok(plan)
}

fn add_skill(
    project: &Path,
    plan: &mut Plan,
    planned: &mut BTreeSet<String>,
    draft: SkillDraft,
    from: Option<String>,
) {
    planned.insert(draft.name.clone());
    let missing: Vec<Agent> = [Agent::Codex, Agent::Claude]
        .into_iter()
        .filter(|a| !skills::exists(project, *a, &draft.name))
        .collect();
    if missing.is_empty() {
        return;
    }
    plan.preview.actions.push(Action::Skill {
        name: draft.name.clone(),
        from,
        agents: missing.clone(),
    });
    plan.skills.push((draft, missing));
}

pub fn preview(project: &Path, fallback: Lang, structure: Structure) -> Result<Preview> {
    Ok(build(project, fallback, structure)?.preview)
}

/// Copies `relative` into the legacy folder and checks the copy.
fn keep_copy(project: &Path, legacy: &str, relative: &str) -> Result<()> {
    let source = safe::join(project, relative)?;
    let bytes = fs::read(&source)?;
    let target = format!("{legacy}/{relative}");
    let written = safe::write_new(project, &target, &bytes)?;
    if fs::read(&written)? != bytes {
        return Err(CoreError::rule("organize.copy_mismatch", relative));
    }
    Ok(())
}

fn move_into(project: &Path, legacy: &str, relative: &str) -> Result<()> {
    let source = safe::join(project, relative)?;
    let target_relative = format!("{legacy}/{relative}");
    if let Some(parent) = Path::new(&target_relative)
        .parent()
        .and_then(|p| p.to_str())
    {
        safe::create_dirs(project, parent)?;
    }
    let target = safe::join(project, &target_relative)?;
    if fs::symlink_metadata(&target).is_ok() {
        return Err(CoreError::rule("project.file_exists", target_relative));
    }
    fs::rename(&source, &target)?;
    Ok(())
}

/// Applies the plan of `preview`. Refuses if the project changed since.
pub fn apply(project: &Path, fallback: Lang, structure: Structure, token: &str) -> Result<Applied> {
    let plan = build(project, fallback, structure)?;
    if let Some(blocker) = plan.preview.blockers.first() {
        return Err(CoreError::rule("organize.blocked", blocker.path.clone()));
    }
    if plan.preview.token != token {
        return Err(CoreError::rule(
            "organize.changed",
            project.display().to_string(),
        ));
    }
    let lang = plan.preview.language;
    let layout = lang.layout();
    let t = templates::for_lang(lang);
    let now = timefmt::now_secs();

    let legacy_folder = if plan.backups.is_empty() && plan.moves.is_empty() {
        None
    } else {
        let base = format!("{}/organize-{}", layout.legacy, timefmt::stamp(now));
        let mut chosen = base.clone();
        let mut n = 2;
        while lexists(project, &chosen) {
            chosen = format!("{base}-{n}");
            n += 1;
        }
        safe::create_dirs(project, &chosen)?;
        Some(chosen)
    };

    if let Some(legacy) = &legacy_folder {
        for path in &plan.backups {
            keep_copy(project, legacy, path)?;
        }
        for path in &plan.moves {
            move_into(project, legacy, path)?;
        }
        if let Some(folder) = &plan.emptied {
            // Only succeeds when the move left it empty.
            if let Ok(dir) = safe::join(project, folder) {
                let _ = fs::remove_dir(dir);
            }
        }
        let list = |items: &[String]| {
            if items.is_empty() {
                "—".to_string()
            } else {
                items
                    .iter()
                    .map(|i| format!("- {i}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        };
        let note = templates::fill(
            &t.legacy_note,
            &[
                ("date", &timefmt::readable(now)),
                ("rewritten", &list(&plan.backups)),
                ("moved", &list(&plan.moves)),
            ],
        );
        safe::write_new(
            project,
            &format!("{legacy}/{}", t.legacy_note_name),
            note.as_bytes(),
        )?;
    }

    for folder in &plan.folders {
        safe::create_dirs(project, folder)?;
    }
    for write in &plan.writes {
        match write {
            Write::New(path, text) => {
                safe::write_new(project, path, text.as_bytes())?;
            }
            Write::Replace(path, text) => {
                fsx::write_atomic(&safe::join(project, path)?, text.as_bytes())?;
            }
        }
    }
    for (draft, agents) in &plan.skills {
        for agent in agents {
            for (path, text) in skills::files_for(*agent, draft) {
                safe::write_new(project, &path, text.as_bytes())?;
            }
        }
    }
    Ok(Applied {
        legacy_folder,
        actions: plan.preview.actions.len(),
    })
}
