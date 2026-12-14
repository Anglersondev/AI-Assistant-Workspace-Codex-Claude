//! RTK update check against a simulated `git` that answers with the real tag
//! list of rtk-ai/rtk (docs/evidencias/rtk-v1.3.0-2026-12-13/ls-remote-tags.txt).

mod support;

use aiw_core::integrations::rtk_setup::{self, CheckError, Version};
use serde_json::json;
use support::FakeBin;

const TAGS: &str =
    include_str!("../../../../../docs/evidencias/rtk-v1.3.0-2026-12-13/ls-remote-tags.txt");
const LS_REMOTE: [&str; 4] = [
    "ls-remote",
    "--tags",
    "--refs",
    "https://github.com/rtk-ai/rtk.git",
];

const V1_3_0: Version = Version {
    major: 1,
    minor: 3,
    patch: 0,
};

#[test]
fn latest_release_from_the_real_tag_list() {
    // The list also holds hundreds of dev-…-rc tags; none of them is a release.
    assert_eq!(rtk_setup::latest_release(TAGS), Some(V1_3_0));
}

#[test]
fn update_check_reads_tags_with_git_and_compares() {
    let bin = FakeBin::new();
    let git = bin.install(
        "git",
        json!({ "rules": [{ "args": LS_REMOTE, "stdout": TAGS }] }),
    );

    let older = rtk_setup::check_latest(&git, Some("rtk 1.2.1")).unwrap();
    assert_eq!(older.latest, V1_3_0);
    assert!(older.update_available);

    let same = rtk_setup::check_latest(&git, Some("rtk 1.3.0")).unwrap();
    assert!(!same.update_available);

    // develop builds report 0.49.0: older than the release by number.
    let develop = rtk_setup::check_latest(&git, Some("rtk 0.49.0")).unwrap();
    assert!(develop.update_available);

    let unknown = rtk_setup::check_latest(&git, None).unwrap();
    assert!(!unknown.update_available);

    let calls = bin.calls("git");
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[0]["args"], json!(LS_REMOTE));
}

#[test]
fn update_check_reports_git_failures() {
    let bin = FakeBin::new();
    let git = bin.install(
        "git",
        json!({ "rules": [{ "args": LS_REMOTE, "stderr": "fatal: unable to access 'https://github.com/rtk-ai/rtk.git/': Could not resolve host: github.com\n", "code": 128 }] }),
    );
    let err = rtk_setup::check_latest(&git, Some("rtk 1.3.0")).unwrap_err();
    assert_eq!(err.code(), "rtk.check_failed");
    assert!(matches!(err, CheckError::Failed(ref d) if d.contains("Could not resolve host")));

    let empty = FakeBin::new();
    let git = empty.install(
        "git",
        json!({ "rules": [{ "args": LS_REMOTE, "stdout": "" }] }),
    );
    assert_eq!(
        rtk_setup::check_latest(&git, None).unwrap_err().code(),
        "rtk.no_release"
    );
}
