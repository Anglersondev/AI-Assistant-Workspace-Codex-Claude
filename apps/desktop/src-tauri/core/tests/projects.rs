//! Projects in temporary folders: creation, the list, organizing a project of
//! version 1, the context audit, checkpoints, attachments and skills.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use aiw_core::agents::Agent;
use aiw_core::projects::create::{self, CreateRequest, Structure};
use aiw_core::projects::organize::{self, Action};
use aiw_core::projects::progress::{self, Checkpoint};
use aiw_core::projects::registry::{MAX_RECENTS, Profile, Registry};
use aiw_core::projects::skills::{self, SkillDraft};
use aiw_core::projects::{Lang, attachments, context, detect, layout};

fn request(parent: &Path, name: &str, language: Lang, structure: Structure) -> CreateRequest {
    CreateRequest {
        parent: parent.to_path_buf(),
        name: name.into(),
        language,
        structure,
        group: None,
        git_init: false,
    }
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path.as_ref()).unwrap_or_else(|e| panic!("{}: {e}", path.as_ref().display()))
}

/// Every file under `root`, relative, with its bytes.
fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read(&path).unwrap());
            }
        }
    }
    out
}

#[test]
fn essential_project_has_the_shared_structure_and_never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let req = request(dir.path(), "Meu site", Lang::PtBr, Structure::Essential);
    let created = create::create(&req, None).unwrap();
    let root = dir.path().join("Meu site");
    assert_eq!(created.plan.target, root);
    assert_eq!(created.git_initialized, None);

    let agents = read(root.join("AGENTS.md"));
    assert!(agents.contains("Atualize DOCS/ANDAMENTO.md"));
    assert!(!agents.contains('{'), "unfilled placeholder in AGENTS.md");
    assert!(read(root.join("CLAUDE.md")).starts_with("@AGENTS.md\n"));
    assert!(read(root.join("DOCS/ANDAMENTO.md")).starts_with("# Andamento do projeto"));
    for name in [
        "comece-aqui",
        "planejar",
        "continuar",
        "encerrar-sessao",
        "resumo-rapido",
    ] {
        let codex = read(root.join(format!(".agents/skills/{name}/SKILL.md")));
        assert!(codex.starts_with(&format!("---\nname: {name}\ndescription: \"")));
        let claude = read(root.join(format!(".claude/skills/{name}/SKILL.md")));
        assert!(claude.contains("\ndisable-model-invocation: true\n"));
        assert_eq!(
            read(root.join(format!(".agents/skills/{name}/agents/openai.yaml"))),
            "policy:\n  allow_implicit_invocation: false\n"
        );
    }
    assert!(
        read(root.join(".agents/skills/continuar/SKILL.md")).contains("Leia DOCS/ANDAMENTO.md")
    );
    assert!(!root.join("ANEXOS").exists());
    assert!(!root.join("README.md").exists());

    let again = create::create(&req, None).unwrap_err();
    assert_eq!(again.code(), "project.exists");
}

#[test]
fn organized_and_grouped_layout_matches_version_1() {
    let dir = tempfile::tempdir().unwrap();
    let codex_folder = dir.path().join("CODEX");
    fs::create_dir(&codex_folder).unwrap();
    let mut req = request(&codex_folder, "shop", Lang::En, Structure::Organized);
    req.group = Some(Agent::Claude);
    let plan = create::plan(&req).unwrap();
    // A chosen folder named CODEX moves the group one level up.
    assert_eq!(plan.target, dir.path().join("CLAUDE").join("shop"));
    let created = create::create(&req, None).unwrap();
    let root = created.plan.target;
    for folder in ["ATTACHMENTS", "CODE", "DOCS/LEGACY"] {
        assert!(root.join(folder).is_dir(), "{folder}");
    }
    assert!(read(root.join("README.md")).starts_with("# shop\n"));
    assert!(read(root.join(".gitignore")).contains("DOCS/LEGACY/\n"));
    assert!(read(root.join("DOCS/PROGRESS.md")).starts_with("# Project progress"));
}

#[test]
fn every_language_creates_complete_files() {
    let dir = tempfile::tempdir().unwrap();
    for lang in Lang::ALL {
        let req = request(
            dir.path(),
            &format!("p-{}", lang.code()),
            lang,
            Structure::Organized,
        );
        let root = create::create(&req, None).unwrap().plan.target;
        let layout = lang.layout();
        for path in ["AGENTS.md", "CLAUDE.md", layout.progress, "README.md"] {
            let text = read(root.join(path));
            assert!(
                !text.contains("{progress}")
                    && !text.contains("{docs}")
                    && !text.contains("{name}"),
                "{} {path}",
                lang.code()
            );
        }
        let skills = skills::list(&root);
        assert_eq!(skills.len(), 5, "{}", lang.code());
        assert!(
            skills
                .iter()
                .all(|s| s.codex && s.claude && s.description.is_some())
        );
        // The progress file tells the language back.
        assert_eq!(layout::detect(&root, Lang::En), lang, "{}", lang.code());
    }
}

#[test]
fn invalid_names_and_missing_parents_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let bad = request(dir.path(), "a/b", Lang::En, Structure::Essential);
    assert_eq!(
        create::plan(&bad).unwrap_err().code(),
        "project.invalid_name"
    );
    let missing = request(
        &dir.path().join("nope"),
        "x",
        Lang::En,
        Structure::Essential,
    );
    assert_eq!(
        create::plan(&missing).unwrap_err().code(),
        "project.missing"
    );
}

#[test]
fn registry_keeps_favourites_and_twenty_recents() {
    let dir = tempfile::tempdir().unwrap();
    let registry = Registry::new(dir.path().join("data/projects.json"));
    let mut folders = Vec::new();
    for n in 0..25 {
        let folder = dir.path().join(format!("p{n:02}"));
        fs::create_dir(&folder).unwrap();
        folders.push(folder);
    }
    registry.open(&folders[0]).unwrap();
    let favourite = fs::canonicalize(&folders[0]).unwrap();
    registry.set_favorite(&favourite, true).unwrap();
    for folder in &folders[1..] {
        registry.open(folder).unwrap();
    }
    // Opening the same folder twice keeps one entry.
    registry.open(&folders[24].join(".")).unwrap();
    let list = registry.list().unwrap();
    assert_eq!(list.len(), MAX_RECENTS + 1);
    assert_eq!(list[0].entry.path, favourite);
    assert!(list[0].entry.favorite && list[0].exists);

    let profile = Profile {
        agent: Some(Agent::Claude),
        model: Some("opus".into()),
        ..Profile::default()
    };
    let target = list[1].entry.path.clone();
    registry.set_profile(&target, profile.clone()).unwrap();
    assert_eq!(registry.get(&target).unwrap().unwrap().profile, profile);
    let bad = Profile {
        model: Some("--dangerously".into()),
        ..Profile::default()
    };
    assert_eq!(
        registry.set_profile(&target, bad).unwrap_err().code(),
        "project.invalid_profile"
    );
    registry.rename(&target, "Loja").unwrap();
    registry.forget(&target).unwrap();
    assert!(target.is_dir(), "forgetting never touches the folder");
    assert_eq!(
        registry.forget(&target).unwrap_err().code(),
        "project.not_listed"
    );

    fs::write(dir.path().join("data/projects.json"), "{broken").unwrap();
    assert!(
        registry.list().is_err(),
        "a damaged list is an error, not an empty list"
    );
}

/// A pt-BR project exactly as version 1 created it (`lib/projects.sh`).
fn v1_project(root: &Path) {
    let files: &[(&str, &str)] = &[
        (
            "AGENTS.md",
            "# Orientações do projeto — codex\n\n<!-- assistente-ia: instrucoes-do-projeto -->\nAntes de trabalhar, leia e siga INSTRUCOES/PROJETO.md, relativo à raiz deste projeto.\nConsulte INSTRUCOES/, DOCS/ e ANEXOS/ quando forem relevantes.\nPROMPTS/ contém pedidos reutilizáveis. Execute o pedido escolhido pelo usuário.\nUse sempre pnpm neste repositório.\n",
        ),
        (
            "CLAUDE.md",
            "# Orientações do projeto — claude\n\n<!-- assistente-ia: instrucoes-do-projeto -->\n@INSTRUCOES/PROJETO.md\nConsulte INSTRUCOES/, DOCS/ e ANEXOS/ quando forem relevantes.\nPROMPTS/ contém pedidos reutilizáveis. Execute o pedido escolhido pelo usuário.\n",
        ),
        (
            "INSTRUCOES/PROJETO.md",
            "# Instruções permanentes deste projeto\n\n## Objetivo e contexto\n- Objetivo: loja da fazenda com reservas.\n",
        ),
        (
            "DOCS/ANDAMENTO.md",
            "# Andamento do projeto\n\n## O que funciona\n- Login.\n",
        ),
        (
            "PROMPTS/COMECE-AQUI.md",
            "Leia INSTRUCOES/PROJETO.md e faça a tarefa (versão editada).\n",
        ),
        ("PROMPTS/PLANEJAR.md", "Planeje.\n"),
        ("PROMPTS/CONTINUAR.md", "Continue.\n"),
        ("PROMPTS/ENCERRAR-SESSAO.md", "Encerre.\n"),
        ("PROMPTS/RESUMO-RAPIDO.md", "Resuma.\n"),
        (
            "PROMPTS/REVISAR-SEGURANÇA.md",
            "# Revisar segurança\nProcure falhas de segurança.\n",
        ),
        ("PROMPTS/imagem.png", "not really a png"),
        (".assistente-ia/tool", "codex\n"),
        ("index.html", "<h1>loja</h1>\n"),
    ];
    for (path, text) in files {
        let full = root.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
}

#[test]
fn organizing_a_version_1_project_keeps_every_original() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("loja");
    v1_project(&root);
    let before = tree(&root);

    let preview = organize::preview(&root, Lang::En, Structure::Essential).unwrap();
    assert_eq!(preview.language, Lang::PtBr);
    assert!(preview.v1);
    assert!(preview.blockers.is_empty());
    assert!(preview.actions.contains(&Action::Rewrite {
        path: "AGENTS.md".into(),
        reason: "agents_from_v1"
    }));
    assert!(preview.actions.contains(&Action::Rewrite {
        path: "CLAUDE.md".into(),
        reason: "claude_imports_agents"
    }));
    assert!(preview.actions.contains(&Action::Move {
        path: "INSTRUCOES/PROJETO.md".into()
    }));
    assert!(preview.actions.contains(&Action::Move {
        path: "PROMPTS".into()
    }));
    assert!(preview.actions.iter().any(|a| matches!(a, Action::Skill { name, from: Some(f), .. } if name == "revisar-seguranca" && f.ends_with("REVISAR-SEGURANÇA.md"))));

    let applied = organize::apply(&root, Lang::En, Structure::Essential, &preview.token).unwrap();
    let legacy = applied.legacy_folder.expect("originals were kept");
    assert!(legacy.starts_with("DOCS/LEGADO/organize-"));

    // Every original file is still there, byte for byte: in place, or in the
    // legacy folder under the same relative path.
    let after = tree(&root);
    for (path, bytes) in &before {
        let kept = after.get(&format!("{legacy}/{path}"));
        let in_place = after.get(path);
        assert!(
            kept == Some(bytes) || in_place == Some(bytes),
            "{path} was lost"
        );
    }
    assert!(root.join(format!("{legacy}/LEIA-ME.txt")).is_file());
    assert!(!root.join("PROMPTS").exists());
    assert!(
        !root.join("INSTRUCOES").exists(),
        "the emptied folder is removed"
    );

    let agents = read(root.join("AGENTS.md"));
    assert!(agents.starts_with("# Instruções permanentes deste projeto"));
    assert!(
        agents.contains(
            "## Notas mantidas do AGENTS.md anterior\n\nUse sempre pnpm neste repositório."
        )
    );
    assert!(!agents.contains("assistente-ia"));
    let claude = read(root.join("CLAUDE.md"));
    assert!(claude.starts_with("@AGENTS.md\n"));
    assert!(!claude.contains("@INSTRUCOES/PROJETO.md"));
    let start = read(root.join(".claude/skills/comece-aqui/SKILL.md"));
    assert!(start.contains("(versão editada)"));
    // The instructions file moved to the legacy folder; the skill now points at AGENTS.md.
    assert!(start.contains("Leia AGENTS.md e faça a tarefa"));
    assert!(!start.contains("INSTRUCOES/PROJETO.md"));
    assert!(
        read(root.join(".agents/skills/revisar-seguranca/SKILL.md"))
            .contains("description: \"Revisar segurança\"")
    );
    // The progress file existed and is untouched.
    assert_eq!(
        fs::read(root.join("DOCS/ANDAMENTO.md")).unwrap(),
        before["DOCS/ANDAMENTO.md"]
    );

    // Organizing again has nothing left to do.
    let second = organize::preview(&root, Lang::En, Structure::Essential).unwrap();
    assert!(second.actions.is_empty(), "{:?}", second.actions);
}

#[test]
fn organizing_refuses_overrides_links_and_stale_previews() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("p");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("CLAUDE.md"), "Regras.\n").unwrap();

    let preview = organize::preview(&root, Lang::En, Structure::Essential).unwrap();
    fs::write(root.join("CLAUDE.md"), "Regras mudaram.\n").unwrap();
    let stale = organize::apply(&root, Lang::En, Structure::Essential, &preview.token).unwrap_err();
    assert_eq!(stale.code(), "organize.changed");

    fs::write(root.join("CLAUDE.local.md"), "meu\n").unwrap();
    let blocked = organize::preview(&root, Lang::En, Structure::Essential).unwrap();
    assert_eq!(blocked.blockers[0].code, "organize.override_file");
    assert!(blocked.actions.is_empty());
    assert_eq!(
        organize::apply(&root, Lang::En, Structure::Essential, &blocked.token)
            .unwrap_err()
            .code(),
        "organize.blocked"
    );
    fs::remove_file(root.join("CLAUDE.local.md")).unwrap();

    #[cfg(unix)]
    {
        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, root.join(".claude")).unwrap();
        let linked = organize::preview(&root, Lang::En, Structure::Essential).unwrap();
        assert!(
            linked
                .blockers
                .iter()
                .any(|b| b.code == "organize.link" && b.path == ".claude")
        );
    }
}

#[test]
fn a_claude_only_project_shares_its_text_and_keeps_imports_for_claude() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("api");
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/style.md"), "Estilo.\n").unwrap();
    fs::write(
        root.join("CLAUDE.md"),
        "# API\nUse Rust 2024.\n@docs/style.md\n",
    )
    .unwrap();

    let preview = organize::preview(&root, Lang::PtBr, Structure::Organized).unwrap();
    assert!(preview.actions.contains(&Action::CreateFrom {
        path: "AGENTS.md".into(),
        from: "CLAUDE.md".into()
    }));
    organize::apply(&root, Lang::PtBr, Structure::Organized, &preview.token).unwrap();

    assert_eq!(read(root.join("AGENTS.md")), "# API\nUse Rust 2024.\n");
    let claude = read(root.join("CLAUDE.md"));
    assert!(claude.starts_with("@AGENTS.md\n"));
    assert!(claude.trim_end().ends_with("@docs/style.md"));
    assert!(root.join("ANEXOS").is_dir() && root.join("README.md").is_file());
    let legacy = fs::read_dir(root.join("DOCS/LEGADO"))
        .unwrap()
        .flatten()
        .next()
        .unwrap()
        .path();
    assert_eq!(
        read(legacy.join("CLAUDE.md")),
        "# API\nUse Rust 2024.\n@docs/style.md\n"
    );
}

#[test]
fn the_audit_reports_what_each_agent_loads_and_never_a_secret_value() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let token = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let shared = "Sempre rode os testes antes de concluir uma tarefa.\n";
    fs::write(
        root.join("AGENTS.md"),
        format!(
            "{shared}Veja DOCS/NADA.md\nchave {token}\n{}",
            "linha\n".repeat(210)
        ),
    )
    .unwrap();
    fs::write(
        root.join("CLAUDE.md"),
        format!("@AGENTS.md\n@falta.md\n{shared}"),
    )
    .unwrap();
    fs::create_dir_all(root.join("DOCS")).unwrap();
    let mut progress_text = String::from("# Project progress\n");
    for n in 0..7 {
        progress_text.push_str(&format!(
            "\n## Checkpoint · 2026-12-0{n}T10:00Z · codex → claude\n\n### Next step\nx\n"
        ));
    }
    fs::write(root.join("DOCS/PROGRESS.md"), progress_text).unwrap();

    let audit = context::audit(root, Lang::En).unwrap();
    let ids: Vec<&str> = audit.findings.iter().map(|f| f.id).collect();
    for id in [
        "secret",
        "missing_ref",
        "missing_import",
        "long_file",
        "duplicate",
        "checkpoints",
    ] {
        assert!(ids.contains(&id), "{id} missing in {ids:?}");
    }
    let secret = audit.findings.iter().find(|f| f.id == "secret").unwrap();
    assert_eq!(secret.path.as_deref(), Some("AGENTS.md"));
    assert_eq!(secret.value, Some(3));
    assert!(!serde_json::to_string(&audit).unwrap().contains(token));
    assert_eq!(audit.checkpoints, 7);
    let agents = audit.files.iter().find(|f| f.path == "AGENTS.md").unwrap();
    assert!(agents.loaded_by.contains(&Agent::Codex) && agents.loaded_by.contains(&Agent::Claude));
    assert!(audit.claude_bytes > audit.codex_bytes);

    // CLAUDE.md without the import: Claude Code no longer reads AGENTS.md.
    fs::write(root.join("CLAUDE.md"), "Só Claude.\n").unwrap();
    let audit = context::audit(root, Lang::En).unwrap();
    assert!(
        audit
            .findings
            .iter()
            .any(|f| f.id == "claude_misses_agents")
    );

    // Over Codex's 32 KiB.
    fs::write(root.join("AGENTS.md"), "a".repeat(33 * 1024)).unwrap();
    let audit = context::audit(root, Lang::En).unwrap();
    assert!(audit.findings.iter().any(|f| f.id == "codex_limit"));
}

#[test]
fn imports_deeper_than_four_hops_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("CLAUDE.md"), "@a1.md\n").unwrap();
    for n in 1..=5 {
        fs::write(
            root.join(format!("a{n}.md")),
            format!("@a{}.md\n`@nao-e-import.md`\n", n + 1),
        )
        .unwrap();
    }
    fs::write(root.join("a6.md"), "fim\n").unwrap();
    let audit = context::audit(root, Lang::En).unwrap();
    assert!(audit.findings.iter().any(|f| f.id == "import_depth"));
    assert!(
        !audit
            .findings
            .iter()
            .any(|f| f.detail.as_deref() == Some("@nao-e-import.md"))
    );
}

fn checkpoint(next: &str) -> Checkpoint {
    Checkpoint {
        from: Agent::Codex,
        to: Agent::Claude,
        date: "2026-12-14T18:55-03:00".into(),
        files: "src/app.rs".into(),
        tests: String::new(),
        decisions: "Usar SQLite.".into(),
        issues: String::new(),
        next: next.into(),
    }
}

#[test]
fn checkpoints_use_version_1_format_and_compaction_keeps_three() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("DOCS")).unwrap();
    let original = "# Andamento do projeto\n\n## O que funciona\n- Login.\n";
    fs::write(root.join("DOCS/ANDAMENTO.md"), original).unwrap();

    for n in 1..=5 {
        progress::append(root, Lang::En, &checkpoint(&format!("Passo {n}"))).unwrap();
    }
    let text = read(root.join("DOCS/ANDAMENTO.md"));
    assert!(text.starts_with(original));
    assert!(text.contains("\n\n## Checkpoint · 2026-12-14T18:55-03:00 · codex → claude\n\n### Arquivos alterados\nsrc/app.rs\n\n### Testes e resultados\nNenhum teste informado.\n\n### Decisões tomadas\nUsar SQLite.\n\n### Próximo passo\nPasso 1\n"));

    let view = progress::read(root, Lang::En).unwrap();
    assert_eq!(view.language, Lang::PtBr);
    assert_eq!(view.checkpoints.len(), 5);
    assert_eq!(view.checkpoints[4].next.as_deref(), Some("Passo 5"));
    assert_eq!(view.checkpoints[0].from, "codex");

    let archive = progress::compact(root, Lang::En).unwrap().expect("moved");
    assert!(archive.starts_with("DOCS/LEGADO/ANDAMENTO-checkpoints-"));
    let kept = read(root.join("DOCS/ANDAMENTO.md"));
    assert_eq!(progress::checkpoint_count(&kept), 3);
    assert!(kept.starts_with(original));
    assert!(kept.contains(&format!("_Checkpoints anteriores: {archive}_")));
    let moved = read(root.join(&archive));
    assert_eq!(progress::checkpoint_count(&moved), 2);
    assert!(moved.contains("Passo 1") && moved.contains("Passo 2") && !kept.contains("Passo 2"));
    // Nothing was lost: both files together hold every checkpoint.
    assert_eq!(progress::compact(root, Lang::En).unwrap(), None);

    let empty = checkpoint(" ");
    assert_eq!(
        progress::append(root, Lang::En, &empty).unwrap_err().code(),
        "progress.next_required"
    );
}

#[test]
fn a_first_checkpoint_creates_the_progress_file() {
    let dir = tempfile::tempdir().unwrap();
    let written = progress::append(dir.path(), Lang::De, &checkpoint("Weiter")).unwrap();
    assert_eq!(written, "DOCS/PROGRESS.md");
    let text = read(dir.path().join(written));
    assert!(text.starts_with("# Projektfortschritt"));
    assert!(text.contains("### Nächster Schritt\nWeiter\n"));
}

#[test]
fn attachments_are_copied_without_replacing_anything() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("p");
    fs::create_dir(&project).unwrap();
    let source = dir.path().join("logo.png");
    fs::write(&source, b"one").unwrap();
    let first = attachments::attach(&project, Lang::PtBr, std::slice::from_ref(&source)).unwrap();
    assert_eq!(first[0].path, "ANEXOS/logo.png");
    fs::write(&source, b"two").unwrap();
    let second = attachments::attach(&project, Lang::PtBr, std::slice::from_ref(&source)).unwrap();
    assert_eq!(second[0].path, "ANEXOS/logo (2).png");
    assert_eq!(fs::read(project.join("ANEXOS/logo.png")).unwrap(), b"one");
    assert_eq!(
        fs::read(project.join("ANEXOS/logo (2).png")).unwrap(),
        b"two"
    );
    assert!(attachments::attach(&project, Lang::PtBr, &[dir.path().to_path_buf()]).is_err());
}

#[test]
fn skills_are_added_for_both_agents_once() {
    let dir = tempfile::tempdir().unwrap();
    let draft = SkillDraft {
        name: "revisao".into(),
        description: "Revisão de código".into(),
        body: "Revise o diff com cuidado.".into(),
    };
    let written = skills::add(dir.path(), &draft).unwrap();
    assert_eq!(written.len(), 3);
    assert_eq!(
        skills::add(dir.path(), &draft).unwrap_err().code(),
        "skill.exists"
    );
    let bad = SkillDraft {
        name: "Revisão".into(),
        ..draft
    };
    assert_eq!(
        skills::add(dir.path(), &bad).unwrap_err().code(),
        "skill.invalid_name"
    );
    let listed = skills::list(dir.path());
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].description.as_deref(), Some("Revisão de código"));
}

#[test]
fn technologies_come_from_manifests_only() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("CODIGO/app")).unwrap();
    fs::write(
        root.join("CODIGO/app/package.json"),
        r#"{"scripts":{"test":"vitest","build":"vite build"},"dependencies":{"react":"19"}}"#,
    )
    .unwrap();
    fs::write(root.join("CODIGO/app/pnpm-lock.yaml"), "").unwrap();
    let found = detect::detect_project(root, "CODIGO");
    assert_eq!(found.folder, "CODIGO/app");
    assert_eq!(found.technologies, ["Node.js", "React"]);
    assert_eq!(found.commands["test"], "pnpm test");
    assert_eq!(found.commands["build"], "pnpm run build");
    let none = detect::detect_project(&PathBuf::from(root).join("CODIGO/app/node_modules"), "x");
    assert!(none.technologies.is_empty());
}

#[test]
fn git_init_starts_on_main_unless_the_git_config_names_a_branch() {
    let Some(git) = aiw_core::tools::locate(aiw_core::tools::Tool::Git) else {
        eprintln!("git not installed; skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let mut req = request(dir.path(), "com-git", Lang::PtBr, Structure::Essential);
    req.git_init = true;
    let created = create::create(&req, Some(&git)).unwrap();
    assert_eq!(created.git_initialized, Some(true));
    // The person's own choice wins; without one the first branch is main.
    let configured = std::process::Command::new(&git)
        .args(["config", "--get", "init.defaultBranch"])
        .current_dir(&created.plan.target)
        .output()
        .unwrap();
    let configured = String::from_utf8_lossy(&configured.stdout)
        .trim()
        .to_string();
    let expected = if configured.is_empty() {
        "main".to_string()
    } else {
        configured
    };
    let head = read(created.plan.target.join(".git/HEAD"));
    assert_eq!(head.trim(), format!("ref: refs/heads/{expected}"));
    // Nothing is committed.
    assert!(
        !created
            .plan
            .target
            .join(".git/refs/heads")
            .join(&expected)
            .exists()
    );
}
