//! TokenEconomizer integration against the real outputs saved in
//! docs/evidencias/te-2026-12-13 (TokenEconomizer main 7993da5, Claude Code
//! 2.1.346, Codex 0.177.4). Every path is inside a temporary folder.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use aiw_core::agents::Agent;
use aiw_core::integrations::token_economizer::{
    self as te, CloneState, Context, PlanError, PluginState, Profile, Seen, TeAction, TeOutcome,
};
use serde_json::json;
use support::FakeBin;

macro_rules! evidence {
    ($name:literal) => {
        include_str!(concat!(
            "../../../../../docs/evidencias/te-2026-12-13/",
            $name
        ))
    };
}

const CLAUDE_LIST: &str = evidence!("claude-plugin-list-installed.json");
const CLAUDE_EMPTY: &str = evidence!("claude-plugin-list-empty.json");
const CODEX_LIST: &str = evidence!("codex-plugin-list-installed.json");
const CODEX_EMPTY: &str = evidence!("codex-plugin-list-empty.json");
const STATUS: &str = evidence!("status-claude.json");
const CONFIG: &str = evidence!("config-show.json");
const REPOS: &str = evidence!("repos.json");
const DOCTOR: &str = evidence!("doctor.txt");
const DOCTOR_AFTER: &str = evidence!("doctor-after-catalog.txt");

/// The clone path the saved outputs name (`/DATA` replaced the real folder).
fn saved_clone() -> PathBuf {
    PathBuf::from("/DATA/integrations/TokenEconomizer")
}

#[test]
fn plugin_state_comes_from_each_agent_own_list() {
    let clone = saved_clone();
    match te::parse_claude_plugins(CLAUDE_LIST, &clone).unwrap() {
        PluginState::Installed {
            enabled,
            version,
            from_app_clone,
            ..
        } => {
            assert!(enabled);
            assert_eq!(version.as_deref(), Some("0.1.0"));
            assert!(from_app_clone);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        te::parse_claude_plugins(CLAUDE_EMPTY, &clone).unwrap(),
        PluginState::NotInstalled
    );
    match te::parse_codex_plugins(CODEX_LIST, &clone).unwrap() {
        PluginState::Installed {
            enabled,
            from_app_clone,
            ..
        } => assert!(enabled && from_app_clone),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        te::parse_codex_plugins(CODEX_EMPTY, &clone).unwrap(),
        PluginState::NotInstalled
    );
    // Installed from somewhere else: still installed, but not from the app's clone.
    match te::parse_claude_plugins(CLAUDE_LIST, Path::new("/elsewhere")).unwrap() {
        PluginState::Installed { from_app_clone, .. } => assert!(!from_app_clone),
        other => panic!("{other:?}"),
    }
    // A word in a file is not an installation.
    assert!(te::parse_claude_plugins("tokeneconomizer", &clone).is_err());
    assert!(
        te::parse_codex_plugins("{\"plugins\": \"tokeneconomizer@tokeneconomizer\"}", &clone)
            .is_err()
    );
}

#[test]
fn the_list_runs_in_the_account_folder() {
    let bin = FakeBin::new();
    let claude = bin.install(
        "claude",
        json!({ "rules": [{ "args": ["plugin", "list", "--json"], "stdout": CLAUDE_LIST }] }),
    );
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join(".claude-empresa-b");
    fs::create_dir(&folder).unwrap();
    let env = vec![(
        "CLAUDE_CONFIG_DIR".to_string(),
        folder.to_string_lossy().into_owned(),
    )];
    let state = te::plugin_state(Agent::Claude, &claude, &env, &saved_clone());
    assert!(matches!(state, PluginState::Installed { .. }));
    let calls = bin.calls("claude");
    assert_eq!(
        calls[0]["env"]["CLAUDE_CONFIG_DIR"],
        folder.to_string_lossy().as_ref()
    );

    // Found in the real app: Codex refuses a `CODEX_HOME` that does not
    // exist. A missing account folder holds no plugin, and the CLI is not run.
    let missing = vec![(
        "CODEX_HOME".to_string(),
        home.path()
            .join(".codex-empresa-b")
            .to_string_lossy()
            .into_owned(),
    )];
    let codex_calls = bin.install("codex-missing", json!({ "default": { "code": 1 } }));
    assert_eq!(
        te::plugin_state(Agent::Codex, &codex_calls, &missing, &saved_clone()),
        PluginState::NotInstalled
    );
    assert!(bin.calls("codex-missing").is_empty());

    let codex = bin.install(
        "codex",
        json!({ "default": { "code": 1, "stderr": "boom\n" } }),
    );
    assert_eq!(
        te::plugin_state(Agent::Codex, &codex, &[], &saved_clone()),
        PluginState::Unknown {
            detail: "boom".into()
        }
    );
}

#[test]
fn status_config_and_repos_from_real_output() {
    let status = te::parse_status(STATUS).unwrap();
    assert_eq!(status.repo, "proj");
    assert_eq!(status.microskills, "off");
    assert_eq!(status.toolprune, "auto");
    assert_eq!(status.loopguard, "nudge");
    assert_eq!(status.ledger.sessions, 0);
    assert!(status.proposal.is_empty() && status.applied.is_empty());
    assert!(te::parse_status("{}").is_err());

    let config = te::parse_config(CONFIG).unwrap();
    assert_eq!(
        (
            config.microskills.as_str(),
            config.toolprune.as_str(),
            config.loopguard.as_str()
        ),
        ("off", "auto", "nudge")
    );
    // The plugin's defaults are none of the three profiles.
    assert_eq!(Profile::of(&config), None);

    assert!(te::pruned_folders(REPOS, Agent::Claude).is_empty());
    let pruned = json!({ "repos": [{ "pruned": { "claude": { "": 3 } }, "checkouts": ["/p/a"] },
                                   { "pruned": { "codex": { "/p/b": 1 } }, "checkouts": [] }] })
    .to_string();
    assert_eq!(
        te::pruned_folders(&pruned, Agent::Claude),
        [PathBuf::from("/p/a")]
    );
    assert_eq!(
        te::pruned_folders(&pruned, Agent::Codex),
        [PathBuf::from("/p/b")]
    );

    assert_eq!(te::catalog_present(&te::parse_doctor(DOCTOR)), Some(false));
    assert_eq!(
        te::catalog_present(&te::parse_doctor(DOCTOR_AFTER)),
        Some(true)
    );
}

fn git(args: &[&str], cwd: &Path) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("git")
        .status
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn only_a_clone_of_the_official_repository_is_used() {
    let tmp = tempfile::tempdir().unwrap();
    let git_path = aiw_core::process::find_program("git").expect("git");
    let clone = tmp.path().join("TokenEconomizer");
    assert_eq!(te::read_clone(&git_path, &clone), CloneState::Missing);

    fs::create_dir_all(&clone).unwrap();
    git(&["init", "-q"], &clone);
    git(
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ],
        &clone,
    );
    git(
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/someone/TokenEconomizer.git",
        ],
        &clone,
    );
    assert!(matches!(
        te::read_clone(&git_path, &clone),
        CloneState::Other { .. }
    ));

    git(&["remote", "set-url", "origin", te::REPO_URL], &clone);
    match te::read_clone(&git_path, &clone) {
        CloneState::Official { commit } => assert_eq!(commit.len(), 40),
        other => panic!("{other:?}"),
    }
}

fn ctx<'a>(
    agent: Agent,
    program: &'a Path,
    git: &'a Path,
    clone: &'a Path,
    env: &'a [(String, String)],
) -> Context<'a> {
    Context {
        agent,
        agent_program: program,
        git: Some(git),
        clone,
        cloned: true,
        home: Path::new("/home/ana"),
        env,
    }
}

#[test]
fn official_steps_for_each_agent() {
    let clone = PathBuf::from("/data/integrations/TokenEconomizer");
    let env = vec![("CODEX_HOME".to_string(), "/home/ana/.codex-b".to_string())];
    let codex = ctx(
        Agent::Codex,
        Path::new("/bin/codex"),
        Path::new("/bin/git"),
        &clone,
        &env,
    );
    let official = CloneState::Official {
        commit: "a".repeat(40),
    };

    let fresh = te::install_steps(&codex, &CloneState::Missing).unwrap();
    let shown: Vec<String> = fresh.iter().map(|s| s.display()).collect();
    assert_eq!(
        shown,
        [
            "git clone https://github.com/microsoft/TokenEconomizer.git /data/integrations/TokenEconomizer".to_string(),
            "CODEX_HOME='/home/ana/.codex-b' codex plugin marketplace add /data/integrations/TokenEconomizer".to_string(),
            "CODEX_HOME='/home/ana/.codex-b' codex plugin add tokeneconomizer@tokeneconomizer".to_string(),
        ]
    );
    // The clone is shared, so it never gets the account's variable.
    assert!(fresh[0].env.is_empty());
    assert_eq!(te::install_steps(&codex, &official).unwrap().len(), 2);
    assert_eq!(
        te::install_steps(&codex, &CloneState::Other { detail: "x".into() }),
        Err(PlanError::NotOfficial)
    );

    let update: Vec<String> = te::update_steps(&codex, &official)
        .unwrap()
        .iter()
        .map(|s| s.display())
        .collect();
    assert_eq!(
        update[0],
        "git -C /data/integrations/TokenEconomizer pull --ff-only"
    );
    assert!(update[1].ends_with("codex plugin add tokeneconomizer@tokeneconomizer"));
    assert_eq!(
        te::update_steps(&codex, &CloneState::Missing),
        Err(PlanError::NotCloned)
    );

    let claude_env: Vec<(String, String)> = Vec::new();
    let claude = ctx(
        Agent::Claude,
        Path::new("/bin/claude"),
        Path::new("/bin/git"),
        &clone,
        &claude_env,
    );
    assert_eq!(te::update_steps(&claude, &official).unwrap().len(), 1);
    let install: Vec<String> = te::install_steps(&claude, &official)
        .unwrap()
        .iter()
        .map(|s| s.display())
        .collect();
    assert_eq!(
        install[1],
        "claude plugin install tokeneconomizer@tokeneconomizer"
    );

    let tmp = tempfile::tempdir().unwrap();
    let removal: Vec<String> =
        te::uninstall_steps(&claude, &[tmp.path().to_path_buf(), PathBuf::from("/gone")])
            .iter()
            .map(|s| s.display())
            .collect();
    assert_eq!(
        removal.len(),
        3,
        "a folder that no longer exists is skipped"
    );
    assert!(removal[0].contains("toolprune restore"));
    assert_eq!(
        removal[1],
        "claude plugin uninstall tokeneconomizer@tokeneconomizer"
    );
    assert_eq!(
        removal[2],
        "claude plugin marketplace remove tokeneconomizer"
    );

    assert_eq!(
        te::refresh_catalog_steps(&codex),
        Err(PlanError::ClaudeOnly)
    );
    assert_eq!(
        te::refresh_catalog_steps(&claude).unwrap()[0].args,
        ["--host", "claude", "toolprune", "refresh-catalog"]
    );
    assert_eq!(te::restore_steps(&claude, None), Err(PlanError::NoProject));
    let project = tmp.path();
    let apply = &te::apply_proposal_steps(&codex, Some(project)).unwrap()[0];
    assert_eq!(
        apply.args,
        [
            "--host",
            "codex",
            "--cwd",
            &project.to_string_lossy(),
            "toolprune",
            "apply"
        ]
    );
    assert_eq!(apply.cwd, project);
}

fn seen(plugin: PluginState, commit: Option<&str>) -> Seen {
    Seen {
        plugin,
        commit: commit.map(str::to_string),
        catalog: None,
        applied: None,
    }
}

#[test]
fn outcomes_come_from_the_state_read_again() {
    let installed = PluginState::Installed {
        enabled: true,
        version: Some("0.1.0".into()),
        from_app_clone: true,
        source: None,
    };
    let none = seen(PluginState::NotInstalled, Some("a"));
    let after = seen(installed.clone(), Some("a"));
    assert_eq!(
        te::outcome(TeAction::Install, None, &none, &after),
        TeOutcome::Installed {
            version: Some("0.1.0".into()),
            enabled: true
        }
    );
    // Every step exited 0 but the list does not show the plugin.
    assert_eq!(
        te::outcome(TeAction::Install, None, &none, &none),
        TeOutcome::NotInstalledYet
    );
    assert_eq!(
        te::outcome(TeAction::Install, Some((1, Some(1))), &none, &none),
        TeOutcome::Failed {
            step: 1,
            code: Some(1)
        }
    );
    assert_eq!(
        te::outcome(
            TeAction::Update,
            None,
            &seen(installed.clone(), Some("a")),
            &seen(installed.clone(), Some("b"))
        ),
        TeOutcome::Updated {
            from: "a".into(),
            to: "b".into()
        }
    );
    assert_eq!(
        te::outcome(TeAction::Update, None, &after, &after),
        TeOutcome::Unchanged { commit: "a".into() }
    );
    // Codex says "Removed" even when nothing was installed: only the list decides.
    assert_eq!(
        te::outcome(TeAction::Uninstall, None, &after, &none),
        TeOutcome::Removed
    );
    assert_eq!(
        te::outcome(TeAction::Uninstall, None, &after, &after),
        TeOutcome::StillInstalled
    );
    let mut catalog = seen(PluginState::NotInstalled, None);
    catalog.catalog = Some(true);
    assert_eq!(
        te::outcome(TeAction::RefreshCatalog, None, &none, &catalog),
        TeOutcome::CatalogRecorded
    );
    assert_eq!(
        te::outcome(TeAction::RefreshCatalog, None, &none, &none),
        TeOutcome::NotConfirmed
    );

    // Applying a proposal counts only when `te status` lists more pruned tools.
    let with = |applied| Seen {
        applied: Some(applied),
        ..seen(PluginState::NotInstalled, None)
    };
    assert_eq!(
        te::outcome(TeAction::ApplyProposal, None, &with(0), &with(3)),
        TeOutcome::ProposalApplied { applied: 3 }
    );
    assert_eq!(
        te::outcome(TeAction::ApplyProposal, None, &with(2), &with(2)),
        TeOutcome::NotConfirmed
    );
    assert_eq!(
        te::outcome(TeAction::Restore, None, &with(2), &with(0)),
        TeOutcome::Restored
    );
}

#[cfg(unix)]
#[test]
fn config_is_read_back_after_it_is_set() {
    use aiw_core::integrations::token_economizer::Mechanism;

    // A fake `te` inside a fake clone answers with the real `config show` output.
    let tmp = tempfile::tempdir().unwrap();
    let clone = tmp.path().join("TokenEconomizer");
    let scripts = clone.join("plugin").join("scripts");
    fs::create_dir_all(&scripts).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_aiw-fake-tool"), scripts.join("te")).unwrap();
    let project = tmp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    let cwd = project.to_string_lossy().to_string();
    let economy = CONFIG
        .replace("\"microskills\": \"off\"", "\"microskills\": \"envfacts\"")
        .replace("\"toolprune\": \"auto\"", "\"toolprune\": \"propose\"")
        .replace("\"loopguard\": \"nudge\"", "\"loopguard\": \"off\"");
    fs::write(
        scripts.join("te.spec.json"),
        json!({ "rules": [
            { "args": ["--cwd", cwd, "config", "set", "microskills=envfacts", "toolprune=propose", "loopguard=off"],
              "stdout": "ok\n",
              "write": [{ "path": scripts.join("te.spec.json").to_string_lossy(),
                          "content": json!({ "default": { "stdout": economy } }).to_string() }] },
        ], "default": { "stdout": CONFIG } })
        .to_string(),
    )
    .unwrap();
    assert_eq!(
        Profile::of(&te::config(&clone, &project, &[]).unwrap()),
        None
    );
    let values: Vec<(Mechanism, String)> = Mechanism::ALL
        .iter()
        .map(|m| (*m, Profile::Economy.mechanisms().get(*m).to_string()))
        .collect();
    let after = te::apply_config(&clone, &project, &values, false, &[]).unwrap();
    assert_eq!(Profile::of(&after), Some(Profile::Economy));
}
