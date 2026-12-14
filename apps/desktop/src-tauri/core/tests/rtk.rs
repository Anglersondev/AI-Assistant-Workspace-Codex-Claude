//! RTK integration against a simulated `rtk` that answers with RTK's real
//! outputs (docs/evidencias/rtk-2026-12-13, identical in RTK 1.3.0). Nothing touches the real
//! home folder: every path is inside a temporary folder.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use aiw_core::agents::Agent;
use aiw_core::backup;
use aiw_core::integrations::rtk::{self, HookAction, HookState, Identity, RtkError};
use aiw_core::tools::{self, Tool};
use serde_json::{Value, json};
use support::FakeBin;

macro_rules! evidence {
    ($name:literal) => {
        include_str!(concat!(
            "../../../../../docs/evidencias/rtk-2026-12-13/",
            $name
        ))
    };
}

const GAIN: &str = evidence!("gain-all.json");
const HELP: &str = evidence!("init-help.txt");
const CLAUDE_ACTIVE: &str = evidence!("show-claude-active.txt");
const CLAUDE_INACTIVE: &str = evidence!("show-claude-inactive.txt");
const CLAUDE_PARTIAL: &str = evidence!("show-claude-partial.txt");
const CODEX_INACTIVE: &str = evidence!("show-codex-inactive.txt");

fn rule(args: &[&str], stdout: &str) -> Value {
    json!({ "args": args, "stdout": stdout })
}

fn base_rules(claude_show: &str) -> Vec<Value> {
    vec![
        rule(&["--version"], "rtk 0.49.0\n"),
        rule(&["gain", "--all", "--format", "json"], GAIN),
        rule(&["init", "--help"], HELP),
        rule(&["init", "--show"], claude_show),
        rule(&["init", "--codex", "--show"], CODEX_INACTIVE),
    ]
}

fn calls_args(bin: &FakeBin) -> Vec<Vec<String>> {
    bin.calls("rtk")
        .into_iter()
        .map(|c| {
            c["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap().to_string())
                .collect()
        })
        .collect()
}

fn probe(bin: &FakeBin, cwd: &Path) -> tools::Probe {
    tools::probe_in(Tool::Rtk, bin.path().as_os_str(), cwd)
}

#[test]
fn status_confirms_identity_reads_savings_and_both_hooks() {
    let bin = FakeBin::new();
    bin.install("rtk", json!({ "rules": base_rules(CLAUDE_ACTIVE) }));
    let home = tempfile::tempdir().unwrap();

    let status = rtk::status_of(probe(&bin, home.path()), home.path());
    assert_eq!(status.identity, Some(Identity::Confirmed));
    assert_eq!(status.savings.as_ref().unwrap().summary.total_saved, 53);
    let state = |agent| {
        status
            .hooks
            .iter()
            .find(|h| h.agent == agent)
            .unwrap()
            .state
    };
    assert_eq!(state(Agent::Claude), HookState::Active);
    assert_eq!(state(Agent::Codex), HookState::Inactive);

    // Reading never changes anything: only read commands ran, from the home folder.
    for call in bin.calls("rtk") {
        let args: Vec<&str> = call["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a.as_str().unwrap())
            .collect();
        assert!(
            args == ["--version"]
                || args == ["gain", "--all", "--format", "json"]
                || args.contains(&"--show"),
            "unexpected call {args:?}"
        );
    }
}

#[test]
fn a_program_called_rtk_that_is_not_rtk_is_never_initialized() {
    let bin = FakeBin::new();
    // Rust Type Kit has no `gain` subcommand.
    bin.install(
        "rtk",
        json!({ "rules": [rule(&["--version"], "rtk 0.1.0\n")],
                "default": { "code": 2, "stderr": "error: unrecognized subcommand 'gain'\n" } }),
    );
    let home = tempfile::tempdir().unwrap();
    let status = rtk::status_of(probe(&bin, home.path()), home.path());
    assert!(
        matches!(status.identity, Some(Identity::NotRtk { ref detail }) if detail.contains("gain"))
    );
    assert!(status.hooks.is_empty());
    assert!(
        calls_args(&bin)
            .iter()
            .all(|a| a.first().map(String::as_str) != Some("init"))
    );
}

#[test]
fn broken_rtk_is_reported_and_nothing_else_runs() {
    let bin = FakeBin::new();
    bin.install(
        "rtk",
        json!({ "default": { "code": 1, "stderr": "rtk: cannot open database\n" } }),
    );
    let home = tempfile::tempdir().unwrap();
    let status = rtk::status_of(probe(&bin, home.path()), home.path());
    assert!(status.identity.is_none());
    assert_eq!(calls_args(&bin), vec![vec!["--version".to_string()]]);
}

struct Setup {
    bin: FakeBin,
    home: tempfile::TempDir,
    claude_dir: PathBuf,
    settings: PathBuf,
    original_settings: &'static str,
}

/// A temporary `~/.claude` with a settings.json, and an rtk whose
/// `init -g --auto-patch` behaves like RTK 1.3.0 and 0.49.0 in a terminal.
fn claude_setup(after_apply_show: &str) -> Setup {
    let bin = FakeBin::new();
    let home = tempfile::tempdir().unwrap();
    let claude_dir = home.path().join("Config dir with spaces").join(".claude");
    fs::create_dir_all(&claude_dir).unwrap();
    let settings = claude_dir.join("settings.json");
    let original_settings = "{\n  \"model\": \"opus\",\n  \"hooks\": {}\n}\n";
    fs::write(&settings, original_settings).unwrap();
    let rtk_md = claude_dir.join("RTK.md");

    let d = claude_dir.display();
    let preview = format!(
        "[dry-run] would create RTK.md: {d}/RTK.md\n[dry-run] awareness level: default\n[dry-run] would add @RTK.md reference to CLAUDE.md: {d}/CLAUDE.md\n[dry-run] would patch settings.json (PreToolUse, matcher \"Bash\"): {d}/settings.json\n\n[dry-run] Nothing written.\n"
    );
    let spec_path = bin.path().join("rtk.spec.json");
    let mut after_rules = base_rules(after_apply_show);
    after_rules.push(rule(&["init", "-g", "--auto-patch", "--dry-run"], &preview));
    let after_spec = json!({ "rules": after_rules }).to_string();

    let mut rules = base_rules(CLAUDE_INACTIVE);
    rules.push(rule(&["init", "-g", "--auto-patch", "--dry-run"], &preview));
    rules.push(json!({
        "args": ["init", "-g", "--auto-patch"],
        "stdout": "\nRTK hook registered (global).\n",
        "write": [
            { "path": settings.display().to_string(),
              "content": "{\n  \"model\": \"opus\",\n  \"hooks\": {\"PreToolUse\": []}\n}\n" },
            { "path": rtk_md.display().to_string(), "content": "# RTK\n" },
            { "path": claude_dir.join("settings.json.bak").display().to_string(),
              "content": original_settings },
            { "path": spec_path.display().to_string(), "content": after_spec }
        ]
    }));
    bin.install("rtk", json!({ "rules": rules }));
    Setup {
        bin,
        home,
        claude_dir,
        settings,
        original_settings,
    }
}

fn program(setup: &Setup) -> PathBuf {
    probe(&setup.bin, setup.home.path()).path.unwrap()
}

#[test]
fn enable_claude_previews_backs_up_applies_verifies_and_restores() {
    let setup = claude_setup(CLAUDE_ACTIVE);
    let backups = setup.home.path().join("backups");

    let plan = rtk::plan(
        &program(&setup),
        Agent::Claude,
        HookAction::Enable,
        &setup.claude_dir,
        setup.home.path(),
    )
    .unwrap();
    assert!(plan.preview.contains("would patch settings.json"));
    assert_eq!(plan.args, ["init", "-g", "--auto-patch"]);
    let settings_snapshot = plan
        .files
        .iter()
        .find(|f| f.path == setup.settings)
        .unwrap();
    assert_eq!(
        settings_snapshot.content.as_deref(),
        Some(setup.original_settings.as_bytes())
    );
    assert!(
        plan.files
            .iter()
            .any(|f| f.path.ends_with("RTK.md") && f.content.is_none())
    );
    // The preview wrote nothing.
    assert_eq!(
        fs::read_to_string(&setup.settings).unwrap(),
        setup.original_settings
    );
    assert!(!backups.exists());

    let report = rtk::apply(&plan, &backups).unwrap();
    assert!(report.confirmed, "{report:?}");
    assert_eq!(report.after.state, HookState::Active);
    assert_ne!(
        fs::read_to_string(&setup.settings).unwrap(),
        setup.original_settings
    );

    let listed = backup::list(&backups);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, report.backup_id);
    assert_eq!(listed[0].manifest.label, "rtk-enable-claude");

    let restored = backup::restore(&backups, &report.backup_id).unwrap();
    assert_eq!(
        fs::read_to_string(&setup.settings).unwrap(),
        setup.original_settings
    );
    assert!(!setup.claude_dir.join("RTK.md").exists());
    assert!(restored.removed.iter().any(|p| p.ends_with("RTK.md")));
    // RTK's own copy, written without a mention in the preview, goes too.
    assert!(!setup.claude_dir.join("settings.json.bak").exists());
    // The restore itself can be undone.
    assert_eq!(backup::list(&backups).len(), 2);
}

/// With an account, the folder variable reaches RTK's preview, the change
/// and the check after it, and the backup records it.
#[test]
fn an_account_folder_reaches_every_rtk_call() {
    let setup = claude_setup(CLAUDE_ACTIVE);
    let backups = setup.home.path().join("backups");
    let env = vec![(
        "CLAUDE_CONFIG_DIR".to_string(),
        setup.claude_dir.display().to_string(),
    )];
    let plan = rtk::plan_as(
        &program(&setup),
        Agent::Claude,
        HookAction::Enable,
        &setup.claude_dir,
        setup.home.path(),
        &env,
    )
    .unwrap();
    let report = rtk::apply(&plan, &backups).unwrap();
    assert!(report.confirmed, "{report:?}");
    let folder = setup.claude_dir.display().to_string();
    let with_folder: Vec<Vec<String>> = setup
        .bin
        .calls("rtk")
        .into_iter()
        .filter(|c| c["env"]["CLAUDE_CONFIG_DIR"] == folder.as_str())
        .map(|c| {
            c["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap().to_string())
                .collect()
        })
        .collect();
    for expected in [
        vec!["init", "-g", "--auto-patch", "--dry-run"],
        vec!["init", "-g", "--auto-patch"],
        vec!["init", "--show"],
    ] {
        assert!(
            with_folder.iter().any(|c| c == &expected),
            "{expected:?} in {with_folder:?}"
        );
    }
    let listed = backup::list(&backups);
    assert_eq!(
        listed[0].manifest.command[0],
        format!("CLAUDE_CONFIG_DIR={folder}")
    );

    // The status reads each agent's hook with that agent's variable.
    let status = rtk::status_as(
        probe(&setup.bin, setup.home.path()),
        setup.home.path(),
        &|agent| match agent {
            Agent::Claude => env.clone(),
            Agent::Codex => Vec::new(),
        },
    );
    assert_eq!(status.hooks.len(), 2);
}

#[test]
fn apply_refuses_when_a_file_changed_after_the_preview() {
    let setup = claude_setup(CLAUDE_ACTIVE);
    let backups = setup.home.path().join("backups");
    let plan = rtk::plan(
        &program(&setup),
        Agent::Claude,
        HookAction::Enable,
        &setup.claude_dir,
        setup.home.path(),
    )
    .unwrap();
    fs::write(&setup.settings, "{\"edited\": true}\n").unwrap();

    let error = rtk::apply(&plan, &backups).unwrap_err();
    assert!(matches!(error, RtkError::Changed(_)), "{error}");
    assert!(!backups.exists());
    assert!(
        !calls_args(&setup.bin)
            .iter()
            .any(|a| a == &["init", "-g", "--auto-patch"])
    );
}

#[test]
fn success_exit_is_not_enough_when_rtk_show_disagrees() {
    // RTK says "hook registered" but its own check still finds no hook.
    let setup = claude_setup(CLAUDE_PARTIAL);
    let plan = rtk::plan(
        &program(&setup),
        Agent::Claude,
        HookAction::Enable,
        &setup.claude_dir,
        setup.home.path(),
    )
    .unwrap();
    let report = rtk::apply(&plan, &setup.home.path().join("backups")).unwrap();
    assert_eq!(report.exit_code, Some(0));
    assert!(report.output.contains("RTK hook registered"));
    assert!(!report.confirmed);
    assert_eq!(report.after.state, HookState::Partial);
}

#[test]
fn a_flag_missing_from_this_rtk_is_refused_before_anything_runs() {
    let bin = FakeBin::new();
    bin.install(
        "rtk",
        json!({ "rules": [
            rule(&["--version"], "rtk 0.20.0\n"),
            rule(&["init", "--help"], "Usage: rtk init [OPTIONS]\n  -g, --global\n      --codex\n      --uninstall\n      --dry-run\n"),
        ]}),
    );
    let home = tempfile::tempdir().unwrap();
    let program = probe(&bin, home.path()).path.unwrap();
    let error = rtk::plan(
        &program,
        Agent::Claude,
        HookAction::Enable,
        &home.path().join(".claude"),
        home.path(),
    )
    .unwrap_err();
    assert!(matches!(error, RtkError::MissingFlag(ref f) if f == "--auto-patch"));
    // Only the version check and the help ran; no preview, no change.
    assert_eq!(
        calls_args(&bin),
        vec![
            vec!["--version".to_string()],
            vec!["init".to_string(), "--help".to_string()]
        ]
    );
}
