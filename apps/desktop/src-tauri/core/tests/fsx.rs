use std::fs;

use aiw_core::fsx::write_atomic;

#[test]
fn creates_missing_folders_and_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("a b/ção/state.json");
    write_atomic(&target, b"{}").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"{}");
}

#[test]
fn replaces_content_and_leaves_no_temporary_files() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("state.json");
    write_atomic(&target, b"first").unwrap();
    write_atomic(&target, b"second").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"second");
    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("state.json")]);
}

#[test]
fn path_without_parent_is_refused() {
    assert_eq!(
        write_atomic(std::path::Path::new(""), b"x")
            .unwrap_err()
            .code(),
        "no_parent"
    );
}

#[cfg(unix)]
#[test]
fn keeps_the_permissions_of_the_file_it_replaces() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("settings.json");
    fs::write(&target, b"old").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    write_atomic(&target, b"new").unwrap();
    assert_eq!(
        fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[cfg(unix)]
#[test]
fn refuses_to_write_through_a_symbolic_link() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside.txt");
    fs::write(&outside, b"keep").unwrap();
    let link = dir.path().join("state.json");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    let error = write_atomic(&link, b"attack").unwrap_err();
    assert_eq!(error.code(), "symlink_target");
    assert_eq!(fs::read(&outside).unwrap(), b"keep");
}
