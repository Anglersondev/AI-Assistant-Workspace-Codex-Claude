//! The Diagnostics page against the real answers of `codex doctor --json`
//! (0.177.4) and `claude doctor` (2.1.347), saved in
//! `docs/evidencias/diag-2026-12-14`, and against simulated CLIs.

mod support;

use std::path::{Path, PathBuf};

use aiw_core::diagnostics::{
    self, ClaudeDoctor, ErrorEntry, ReportInput, SystemInfo, parse_claude_doctor,
    parse_codex_doctor,
};
use aiw_core::tools::{Probe, ProbeState, Tool};
#[cfg(unix)]
use serde_json::json;
#[cfg(unix)]
use support::FakeBin;

const CODEX_JSON: &str =
    include_str!("../../../../../docs/evidencias/diag-2026-12-14/codex-0.177.4-doctor.json");
const CLAUDE_TEXT: &str =
    include_str!("../../../../../docs/evidencias/diag-2026-12-14/claude-2.1.347-doctor.txt");

#[test]
fn the_real_codex_report_is_read_worst_first() {
    let doctor = parse_codex_doctor(CODEX_JSON).expect("report");
    assert_eq!(doctor.overall, "fail");
    assert_eq!(doctor.version.as_deref(), Some("0.177.4"));
    assert_eq!(doctor.checks.len(), 21);
    let statuses: Vec<&str> = doctor.checks.iter().map(|c| c.status.as_str()).collect();
    assert_eq!(&statuses[..4], ["fail", "fail", "warning", "warning"]);
    assert!(statuses[4..].iter().all(|s| *s == "ok"));
    let auth = &doctor.checks[0];
    assert_eq!(auth.id, "auth.credentials");
    assert_eq!(auth.summary, "no Codex credentials were found");
    assert_eq!(
        auth.remediation.as_deref(),
        Some("Run codex login or provide an API key through a supported auth env var.")
    );
    // List values (such as the config.toml path and its state) are joined.
    let config = doctor
        .checks
        .iter()
        .find(|c| c.id == "config.load")
        .unwrap();
    let toml = config
        .details
        .iter()
        .find(|d| d.name == "config.toml")
        .unwrap();
    assert_eq!(toml.value, "/tmp/p8/home/.codex/config.toml, missing");
}

#[test]
fn text_that_is_not_the_report_is_refused() {
    assert!(parse_codex_doctor("").is_none());
    assert!(parse_codex_doctor("WARNING: proceeding").is_none());
    assert!(parse_codex_doctor("{\"overallStatus\":\"ok\"}").is_none());
}

#[test]
fn the_real_claude_report_keeps_its_text_and_counts_warnings() {
    let doctor = parse_claude_doctor(CLAUDE_TEXT);
    assert_eq!(doctor.warnings, Some(5));
    assert!(
        doctor
            .text
            .starts_with("Claude Code doctor\n\nRunning: native (2.1.347)")
    );
    assert!(
        doctor
            .text
            .ends_with("run /doctor in a Claude Code session on this machine.")
    );
}

#[test]
fn credentials_in_a_doctor_answer_never_reach_the_screen() {
    let codex = CODEX_JSON.replacen(
        "no Codex credentials were found",
        "key sk-proj-abcdefghijklmnopqrstuvwxyz012345 rejected",
        1,
    );
    let doctor = parse_codex_doctor(&codex).unwrap();
    assert_eq!(doctor.checks[0].summary, "key [***] rejected");
    let claude = parse_claude_doctor("Token: ghp_abcdefghijklmnopqrstuvwxyz0123456789\n");
    assert_eq!(claude.text, "Token: [***]");
}

#[cfg(unix)]
#[test]
fn doctors_run_from_home_with_the_account_folders() {
    let bin = FakeBin::new();
    let codex = bin.install(
        "codex",
        json!({ "rules": [{ "args": ["doctor", "--json"], "stdout": CODEX_JSON, "stderr": "WARNING: proceeding\n", "code": 1 }], "default": { "code": 2 } }),
    );
    let claude = bin.install(
        "claude",
        json!({ "rules": [{ "args": ["doctor"], "stdout": CLAUDE_TEXT }], "default": { "code": 2 } }),
    );
    let env = vec![("CODEX_HOME".to_string(), "/acct/codex".to_string())];
    // Exit code 1 (a failed check) is not an error: the JSON decides.
    let report = diagnostics::run_codex_doctor(&codex, &env).expect("codex report");
    assert_eq!(report.overall, "fail");
    let env = vec![("CLAUDE_CONFIG_DIR".to_string(), "/acct/claude".to_string())];
    let report = diagnostics::run_claude_doctor(&claude, &env).expect("claude report");
    assert_eq!(report.warnings, Some(5));

    let home = dirs::home_dir().map(|h| std::fs::canonicalize(h).unwrap());
    for (name, variable, folder) in [
        ("codex", "CODEX_HOME", "/acct/codex"),
        ("claude", "CLAUDE_CONFIG_DIR", "/acct/claude"),
    ] {
        let calls = bin.calls(name);
        assert_eq!(calls.len(), 1, "{name}");
        assert_eq!(calls[0]["env"][variable], folder);
        let cwd = PathBuf::from(calls[0]["cwd"].as_str().unwrap());
        assert_eq!(Some(std::fs::canonicalize(cwd).unwrap()), home, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn an_unreadable_answer_names_its_first_line() {
    let bin = FakeBin::new();
    let codex = bin.install(
        "codex",
        json!({ "rules": [], "default": { "stderr": "\nerror: unrecognized subcommand 'doctor'\n", "code": 2 } }),
    );
    let error = diagnostics::run_codex_doctor(&codex, &[]).unwrap_err();
    assert_eq!(error.code(), "diag.unreadable");
    assert!(
        error
            .to_string()
            .contains("unrecognized subcommand 'doctor'")
    );
    let claude = bin.install("claude", json!({ "rules": [], "default": { "code": 1 } }));
    let error = diagnostics::run_claude_doctor(&claude, &[]).unwrap_err();
    assert_eq!(error.code(), "diag.unreadable");
}

fn probes() -> Vec<Probe> {
    vec![
        Probe {
            tool: Tool::Codex,
            path: Some(PathBuf::from("/Users/ana/.npm-global/bin/codex")),
            state: ProbeState::Found {
                version: "codex-cli 0.177.4".into(),
            },
            checked_at: 0,
        },
        Probe {
            tool: Tool::Rtk,
            path: None,
            state: ProbeState::Missing,
            checked_at: 0,
        },
    ]
}

#[test]
fn the_shared_report_hides_home_emails_and_credentials() {
    let system = SystemInfo {
        os: "macos".into(),
        arch: "aarch64".into(),
        os_version: Some("macOS 27.0 (27A100)".into()),
    };
    let input = ReportInput {
        app_version: "0.1.0".into(),
        language: "pt-BR".into(),
        codex: parse_codex_doctor(CODEX_JSON),
        claude: Some(ClaudeDoctor {
            text:
                "Logged in as ana@empresa.com.br\nPath: /Users/ana/.local/bin/claude\n```inner```"
                    .into(),
            warnings: None,
        }),
        errors: vec![ErrorEntry {
            at: "2026-12-14T20:00:00-03:00".into(),
            code: "project.missing".into(),
            detail: "/Users/ana/Projetos/Loja\nghp_abcdefghijklmnopqrstuvwxyz0123456789".into(),
        }],
    };
    let raw = diagnostics::render_report(&system, &probes(), &input, "2026-12-14T20:10:00-03:00");
    let text = diagnostics::sanitize(&raw, Some(Path::new("/Users/ana")));
    assert!(text.starts_with("# AI Assistant Workspace diagnostics\n"));
    assert!(text.contains("- System: macOS 27.0 (27A100) (macos, aarch64)"));
    assert!(text.contains("| codex | codex-cli 0.177.4 | `~/.npm-global/bin/codex` |"));
    assert!(text.contains("| rtk | not found | — |"));
    assert!(text.contains("Overall: **fail** (Codex 0.177.4)"));
    assert!(text.contains("- [fail] `auth.credentials` no Codex credentials were found"));
    // Details of passing checks are left out; those of problems are kept.
    assert!(!text.contains("enabled feature flags"));
    assert!(text.contains("Logged in as [email]"));
    assert!(text.contains("Path: ~/.local/bin/claude"));
    // A fence inside the text cannot close the report's own block.
    assert!(text.contains("'''inner'''"));
    assert!(text.contains("`project.missing` ~/Projetos/Loja [***]"));
    assert!(!text.contains("/Users/ana"));
    assert!(!text.contains("ghp_"));
    assert!(!text.contains("@empresa"));
}

#[test]
fn an_empty_report_says_what_was_not_run() {
    let system = SystemInfo {
        os: "linux".into(),
        arch: "x86_64".into(),
        os_version: None,
    };
    let text = diagnostics::render_report(&system, &[], &ReportInput::default(), "now");
    assert_eq!(text.matches("Not run.").count(), 2);
    assert!(text.contains("- System: unknown version (linux, x86_64)"));
    assert!(text.contains("## Errors seen in the app this session\n\nNone.\n"));
}

#[test]
fn only_the_last_fifty_errors_are_kept() {
    let input = ReportInput {
        errors: (0..60)
            .map(|n| ErrorEntry {
                at: format!("t{n}"),
                code: "x".into(),
                detail: String::new(),
            })
            .collect(),
        ..ReportInput::default()
    };
    let system = SystemInfo {
        os: "linux".into(),
        arch: "x86_64".into(),
        os_version: None,
    };
    let text = diagnostics::render_report(&system, &[], &input, "now");
    assert!(!text.contains("- t9 "));
    assert!(text.contains("- t10 "));
    assert!(text.contains("- t59 "));
}

#[test]
fn reports_are_saved_only_as_text() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("diagnostico.md");
    diagnostics::save_report(&good, "# ok\n").unwrap();
    assert_eq!(std::fs::read_to_string(&good).unwrap(), "# ok\n");
    diagnostics::save_report(&dir.path().join("d.TXT"), "x").unwrap();
    let error = diagnostics::save_report(&dir.path().join("run.sh"), "x").unwrap_err();
    assert_eq!(error.code(), "diag.bad_extension");
    assert!(diagnostics::save_report(&dir.path().join("noext"), "x").is_err());
}
