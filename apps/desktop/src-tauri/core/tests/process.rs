mod support;

use std::time::{Duration, Instant};

use aiw_core::CoreError;
use aiw_core::process::{self, Invocation, OUTPUT_LIMIT};
use serde_json::json;
use support::FakeBin;

/// Arguments that a shell or `cmd.exe` would reinterpret. They must reach the
/// program exactly as given.
const HOSTILE: &[&str] = &[
    "plain",
    "two words",
    "quote \" inside",
    "single ' quote",
    "back\\slash\\",
    "& calc",
    "| more",
    "%PATH%",
    "^caret",
    "<in >out",
    "!bang!",
    "$HOME `id` $(id)",
    "acentuação ção 日本語",
    "",
    "--flag=value with space",
];

#[test]
fn arguments_reach_the_program_unchanged() {
    let bin = FakeBin::new();
    let tool = bin.install("codex", json!({ "default": { "code": 0 } }));
    let out = process::run(&Invocation::new(&tool).args(HOSTILE.iter().copied())).unwrap();
    assert!(out.success());
    let calls = bin.calls("codex");
    assert_eq!(calls.len(), 1);
    let got: Vec<&str> = calls[0]["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(got, HOSTILE);
}

#[test]
fn runs_in_a_folder_with_spaces_and_accents() {
    let bin = FakeBin::new();
    let tool = bin.install("git", json!({ "default": { "code": 0 } }));
    let folder = bin.path().join("Meu Projeto ção (1) & cia");
    std::fs::create_dir(&folder).unwrap();
    process::run(&Invocation::new(&tool).arg("status").cwd(&folder)).unwrap();
    let cwd = bin.calls("git")[0]["cwd"].as_str().unwrap().to_string();
    assert_eq!(
        std::fs::canonicalize(cwd).unwrap(),
        std::fs::canonicalize(&folder).unwrap()
    );
}

#[test]
fn reports_exit_code_and_both_streams() {
    let bin = FakeBin::new();
    let tool = bin.install(
        "rtk",
        json!({ "default": { "stdout": "out", "stderr": "err", "code": 3 } }),
    );
    let out = process::run(&Invocation::new(&tool)).unwrap();
    assert_eq!(out.code, Some(3));
    assert_eq!(out.stdout, "out");
    assert_eq!(out.stderr, "err");
    assert!(!out.success());
}

#[test]
fn stops_a_program_that_runs_past_its_limit() {
    let bin = FakeBin::new();
    let tool = bin.install("claude", json!({ "default": { "sleep_ms": 10_000 } }));
    let started = Instant::now();
    let error =
        process::run(&Invocation::new(&tool).timeout(Duration::from_millis(300))).unwrap_err();
    assert!(matches!(error, CoreError::Timeout { .. }), "{error:?}");
    assert_eq!(error.code(), "timeout");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn keeps_at_most_the_output_limit() {
    let bin = FakeBin::new();
    let tool = bin.install(
        "te",
        json!({ "default": { "stdout": "0123456789abcdef", "repeat": OUTPUT_LIMIT / 16 + 4096 } }),
    );
    let out = process::run(&Invocation::new(&tool).timeout(Duration::from_secs(20))).unwrap();
    assert!(out.truncated);
    assert_eq!(out.stdout.len(), OUTPUT_LIMIT);
}

#[test]
fn missing_program_is_a_spawn_error() {
    let bin = FakeBin::new();
    let error = process::run(&Invocation::new(bin.path().join("does-not-exist"))).unwrap_err();
    assert_eq!(error.code(), "spawn_failed");
}

/// A shell start-up file can leave a background process holding the output
/// open. The call must still end when the program itself ends.
#[cfg(unix)]
#[test]
fn does_not_wait_for_a_background_process_that_keeps_the_output_open() {
    let started = Instant::now();
    let out = process::run(
        &Invocation::new("/bin/sh") // test-only: shell quoting regression
            .args(["-c", "sleep 20 & echo ready"])
            .timeout(Duration::from_secs(10)),
    )
    .unwrap();
    assert!(out.success());
    assert_eq!(out.stdout, "ready\n");
    assert!(started.elapsed() < Duration::from_secs(5));
}
