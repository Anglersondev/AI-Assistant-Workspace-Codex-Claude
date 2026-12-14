mod support;

use std::path::PathBuf;

use aiw_core::agents::auth::AuthState;
use aiw_core::agents::capabilities::{ClaudeCapabilities, CodexCapabilities, ModelInfo};
use aiw_core::agents::launch::{self, LaunchError, LaunchRequest, SessionStart, WorkMode};
use aiw_core::agents::{Agent, Capabilities, auth_status, read_capabilities};
use serde_json::json;
use support::FakeBin;

const CODEX_HELP: &str = include_str!("../../../../../docs/evidencias/cli-2026-12-13/codex.txt");
const CLAUDE_HELP: &str = include_str!("../../../../../docs/evidencias/cli-2026-12-13/claude.txt");

fn codex_caps() -> CodexCapabilities {
    let mut caps = aiw_core::agents::capabilities::parse_codex_help(CODEX_HELP);
    caps.models = vec![
        ModelInfo {
            id: "gpt-6.3-astra".into(),
            label: "GPT-6.3-Astra".into(),
            efforts: vec!["low".into(), "high".into(), "persistent".into()],
            default_effort: Some("low".into()),
        },
        ModelInfo {
            id: "gpt-5.5".into(),
            label: "gpt-5.5".into(),
            efforts: vec!["low".into(), "high".into()],
            default_effort: None,
        },
    ];
    caps
}

fn claude_caps() -> ClaudeCapabilities {
    aiw_core::agents::capabilities::parse_claude_help(CLAUDE_HELP)
}

fn request(agent: Agent, project: PathBuf) -> LaunchRequest {
    LaunchRequest {
        agent,
        project,
        start: SessionStart::New,
        mode: WorkMode::Work,
        model: None,
        effort: None,
        prompt: None,
        account: None,
    }
}

fn project() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Projeto com espaço & 'aspas'");
    std::fs::create_dir(&folder).unwrap();
    let canonical = std::fs::canonicalize(&folder).unwrap();
    #[cfg(windows)]
    let canonical = PathBuf::from(canonical.display().to_string().trim_start_matches(r"\\?\"));
    (dir, canonical)
}

#[test]
fn codex_new_session_uses_safe_defaults() {
    let (_keep, folder) = project();
    let spec = launch::codex(
        &request(Agent::Codex, folder.clone()),
        "codex".as_ref(),
        &codex_caps(),
    )
    .unwrap();
    assert_eq!(spec.cwd, folder);
    assert_eq!(
        spec.args,
        [
            "--cd",
            &folder.display().to_string(),
            "--ask-for-approval",
            "on-request",
            "--sandbox",
            "workspace-write"
        ]
    );
}

#[test]
fn codex_plan_continue_model_effort_and_prompt() {
    let (_keep, folder) = project();
    let mut req = request(Agent::Codex, folder.clone());
    req.mode = WorkMode::Plan;
    req.model = Some("gpt-6.3-astra".into());
    req.effort = Some("persistent".into());
    req.prompt = Some("-rf \"$(id)\" & leia AGENTS.md".into());
    let spec = launch::codex(&req, "codex".as_ref(), &codex_caps()).unwrap();
    let f = folder.display().to_string();
    assert_eq!(
        spec.args,
        [
            "--cd",
            &f,
            "--ask-for-approval",
            "on-request",
            "--sandbox",
            "read-only",
            "--model",
            "gpt-6.3-astra",
            "-c",
            "model_reasoning_effort=\"persistent\"",
            "--",
            "-rf \"$(id)\" & leia AGENTS.md"
        ]
    );

    req.prompt = None;
    req.start = SessionStart::ContinueLast;
    let spec = launch::codex(&req, "codex".as_ref(), &codex_caps()).unwrap();
    assert_eq!(&spec.args[..2], ["resume", "--last"]);
}

#[test]
fn codex_refuses_values_the_cli_does_not_list() {
    let (_keep, folder) = project();
    let mut req = request(Agent::Codex, folder);
    req.model = Some("gpt-made-up".into());
    assert_eq!(
        launch::codex(&req, "codex".as_ref(), &codex_caps()),
        Err(LaunchError::UnknownModel("gpt-made-up".into()))
    );

    req.model = Some("gpt-5.5".into());
    req.effort = Some("persistent".into());
    assert_eq!(
        launch::codex(&req, "codex".as_ref(), &codex_caps()),
        Err(LaunchError::UnknownEffort("persistent".into()))
    );

    // Without a model, a level must be valid for every listed model.
    req.model = None;
    assert!(launch::codex(&req, "codex".as_ref(), &codex_caps()).is_err());
    req.effort = Some("high".into());
    assert!(launch::codex(&req, "codex".as_ref(), &codex_caps()).is_ok());

    let mut no_config = codex_caps();
    no_config.config_override = false;
    assert_eq!(
        launch::codex(&req, "codex".as_ref(), &no_config),
        Err(LaunchError::Unsupported("-c model_reasoning_effort".into()))
    );
}

#[test]
fn claude_work_mode_passes_no_permission_flag() {
    let (_keep, folder) = project();
    let spec = launch::claude(
        &request(Agent::Claude, folder.clone()),
        "claude".as_ref(),
        &claude_caps(),
    )
    .unwrap();
    assert!(spec.args.is_empty());
    assert_eq!(spec.cwd, folder);
}

#[test]
fn claude_plan_history_model_and_effort() {
    let (_keep, folder) = project();
    let mut req = request(Agent::Claude, folder);
    req.mode = WorkMode::Plan;
    req.start = SessionStart::History;
    req.model = Some("opus".into());
    req.effort = Some("xhigh".into());
    let spec = launch::claude(&req, "claude".as_ref(), &claude_caps()).unwrap();
    assert_eq!(
        spec.args,
        [
            "--resume",
            "--permission-mode",
            "plan",
            "--model",
            "opus",
            "--effort",
            "xhigh"
        ]
    );
}

#[test]
fn claude_refuses_effort_levels_from_old_versions() {
    let (_keep, folder) = project();
    let mut req = request(Agent::Claude, folder);
    req.effort = Some("ultracode".into());
    assert_eq!(
        launch::claude(&req, "claude".as_ref(), &claude_caps()),
        Err(LaunchError::UnknownEffort("ultracode".into()))
    );
    req.effort = None;
    req.model = Some("opus; rm -rf ~".into());
    assert!(matches!(
        launch::claude(&req, "claude".as_ref(), &claude_caps()),
        Err(LaunchError::UnknownModel(_))
    ));
}

#[test]
fn missing_project_and_prompt_on_resume_are_refused() {
    let req = request(Agent::Claude, PathBuf::from("/definitely/not/here"));
    assert_eq!(
        launch::claude(&req, "claude".as_ref(), &claude_caps()),
        Err(LaunchError::ProjectMissing)
    );
    let (_keep, folder) = project();
    let mut req = request(Agent::Codex, folder);
    req.start = SessionStart::ContinueLast;
    req.prompt = Some("oi".into());
    assert_eq!(
        launch::codex(&req, "codex".as_ref(), &codex_caps()),
        Err(LaunchError::PromptNeedsNewSession)
    );
}

#[test]
fn auth_status_runs_the_official_commands() {
    let bin = FakeBin::new();
    let codex = bin.install("codex", json!({ "rules": [{ "args": ["login", "status"], "stdout": "Not logged in\n", "code": 1 }] }));
    let claude = bin.install(
        "claude",
        json!({ "rules": [{ "args": ["auth", "status", "--json"], "stdout": "{\"loggedIn\":true,\"authMethod\":\"claude.ai\"}", "code": 0 }] }),
    );
    assert_eq!(
        auth_status(Agent::Codex, &codex, &[]).state,
        AuthState::SignedOut
    );
    let claude_status = auth_status(Agent::Claude, &claude, &[]);
    assert_eq!(claude_status.state, AuthState::SignedIn);
    assert_eq!(claude_status.method.as_deref(), Some("claude.ai"));
}

/// Each account's status is read in its own folder, and the default one
/// gets no variable at all.
#[test]
fn auth_status_runs_in_the_account_folder() {
    let bin = FakeBin::new();
    let claude = bin.install(
        "claude",
        json!({ "rules": [{ "args": ["auth", "status", "--json"], "stdout": "{\"loggedIn\":false}", "code": 1 }] }),
    );
    let folder = bin.path().join(".claude-empresa-b");
    let env = vec![(
        "CLAUDE_CONFIG_DIR".to_string(),
        folder.display().to_string(),
    )];
    assert_eq!(
        auth_status(Agent::Claude, &claude, &env).state,
        AuthState::SignedOut
    );
    let calls = bin.calls("claude");
    assert_eq!(
        calls[0]["env"]["CLAUDE_CONFIG_DIR"],
        folder.display().to_string()
    );
}

#[test]
fn capabilities_come_from_help_and_catalog() {
    let bin = FakeBin::new();
    let catalog = r#"{"models":[{"slug":"gpt-6.3-astra","visibility":"list","supported_reasoning_levels":[{"effort":"low"}]}]}"#;
    let codex = bin.install(
        "codex",
        json!({ "rules": [
            { "args": ["--help"], "stdout": CODEX_HELP },
            { "args": ["debug", "models"], "stdout": catalog }
        ] }),
    );
    let report = read_capabilities(Agent::Codex, &codex, &[]);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let Capabilities::Codex(caps) = report.capabilities else {
        panic!("codex")
    };
    assert_eq!(caps.models.len(), 1);
    assert_eq!(caps.approval_policies, ["on-request", "never"]);
}

#[test]
fn unreadable_catalog_is_reported_not_guessed() {
    let bin = FakeBin::new();
    let codex = bin.install(
        "codex",
        json!({ "rules": [{ "args": ["--help"], "stdout": CODEX_HELP }, { "args": ["debug", "models"], "stderr": "boom", "code": 2 }] }),
    );
    let report = read_capabilities(Agent::Codex, &codex, &[]);
    let Capabilities::Codex(caps) = report.capabilities else {
        panic!("codex")
    };
    assert!(caps.models.is_empty());
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].contains("debug models"));
}

#[test]
fn cmd_shims_refuse_cmd_metacharacters_but_exe_does_not() {
    use aiw_core::agents::launch::{LaunchSpec, check_cmd_shim};
    let spec = |program: &str, arg: &str| LaunchSpec {
        program: program.into(),
        args: vec!["--".into(), arg.into()],
        cwd: ".".into(),
        env: Vec::new(),
    };
    assert!(check_cmd_shim(&spec("C:/npm/codex.cmd", "fix the tests")).is_ok());
    assert!(matches!(
        check_cmd_shim(&spec("C:/npm/codex.CMD", "a & calc")),
        Err(LaunchError::UnsafeForCmdShim(_))
    ));
    assert!(matches!(
        check_cmd_shim(&spec("C:/npm/claude.bat", "100%")),
        Err(LaunchError::UnsafeForCmdShim(_))
    ));
    assert!(check_cmd_shim(&spec("C:/bin/claude.exe", "a & calc")).is_ok());
}
