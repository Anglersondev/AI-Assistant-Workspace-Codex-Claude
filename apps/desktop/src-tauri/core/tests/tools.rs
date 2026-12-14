mod support;

use aiw_core::tools::{ProbeState, Tool, probe_in};
use serde_json::json;
use support::FakeBin;

#[test]
fn missing_tool_is_reported_as_missing() {
    let bin = FakeBin::new();
    let probe = probe_in(Tool::Codex, bin.path().as_os_str(), bin.path());
    assert_eq!(probe.state, ProbeState::Missing);
    assert!(probe.path.is_none());
}

#[test]
fn version_is_the_first_line_of_the_answer() {
    let bin = FakeBin::new();
    let tool = bin.install(
        "codex",
        json!({ "rules": [{ "args": ["--version"], "stdout": "codex-cli 0.177.4\n" }], "default": { "code": 2 } }),
    );
    let probe = probe_in(Tool::Codex, bin.path().as_os_str(), bin.path());
    assert_eq!(
        probe.state,
        ProbeState::Found {
            version: "codex-cli 0.177.4".into()
        }
    );
    assert_eq!(
        std::fs::canonicalize(probe.path.unwrap()).unwrap(),
        std::fs::canonicalize(tool).unwrap()
    );
    assert_eq!(bin.calls("codex")[0]["args"], json!(["--version"]));
}

#[test]
fn failing_version_is_unreadable_with_the_tool_message() {
    let bin = FakeBin::new();
    bin.install(
        "rtk",
        json!({ "default": { "stderr": "rtk: broken install\n", "code": 1 } }),
    );
    let probe = probe_in(Tool::Rtk, bin.path().as_os_str(), bin.path());
    assert_eq!(
        probe.state,
        ProbeState::Unreadable {
            detail: "rtk: broken install".into()
        }
    );
}

#[test]
fn python_falls_back_to_the_second_name() {
    let bin = FakeBin::new();
    bin.install(
        "python",
        json!({ "default": { "stdout": "Python 3.12.4" } }),
    );
    let probe = probe_in(Tool::Python, bin.path().as_os_str(), bin.path());
    assert_eq!(
        probe.state,
        ProbeState::Found {
            version: "Python 3.12.4".into()
        }
    );
}

#[test]
fn probe_serializes_for_the_interface() {
    let bin = FakeBin::new();
    bin.install(
        "claude",
        json!({ "default": { "stdout": "2.1.346 (Claude Code)" } }),
    );
    let value =
        serde_json::to_value(probe_in(Tool::Claude, bin.path().as_os_str(), bin.path())).unwrap();
    assert_eq!(value["tool"], "claude");
    assert_eq!(value["state"], "found");
    assert_eq!(value["version"], "2.1.346 (Claude Code)");
    assert!(value["checked_at"].as_u64().unwrap() > 0);
}
