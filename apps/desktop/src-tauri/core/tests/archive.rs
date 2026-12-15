//! ZIP backups and restores in temporary folders, including hostile ZIPs.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use aiw_core::archive;
use zip::write::SimpleFileOptions;

fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if fs::symlink_metadata(&path).unwrap().is_dir() {
                stack.push(path);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read(&path).unwrap_or_default());
            }
        }
    }
    out
}

fn sample(root: &Path) {
    for (path, text) in [
        ("src/main.rs", "fn main() {}\n"),
        ("README.md", "# app\n"),
        (".env", "SECRET=1\n"),
        (".env.local", "SECRET=2\n"),
        (".env.example", "SECRET=\n"),
        ("node_modules/x/index.js", "x\n"),
        ("keys/server.pem", "pem\n"),
        (".git/config", "[core]\n"),
        ("docs/notas.md", "notas\n"),
    ] {
        let full = root.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
}

#[test]
fn backup_leaves_out_credentials_and_dependencies_and_restores_identically() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("app");
    sample(&project);
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/passwd", project.join("link")).unwrap();

    let preview = archive::backup_preview(&project).unwrap();
    assert_eq!(preview.files, 4, "{preview:?}");
    assert!(preview.excluded.contains(&".env".to_string()));
    assert!(preview.excluded.contains(&".git".to_string()));
    assert!(preview.excluded.contains(&"node_modules".to_string()));
    assert!(preview.excluded.contains(&"keys/server.pem".to_string()));
    #[cfg(unix)]
    assert_eq!(preview.links, ["link"]);
    assert!(preview.secrets.is_empty(), "{:?}", preview.secrets);

    let inside =
        archive::backup_create(&project, &project.join("b.zip"), &preview.token, &[]).unwrap_err();
    assert_eq!(inside.code(), "archive.inside_project");

    let zip_path = dir.path().join("app-copia.zip");
    let done = archive::backup_create(&project, &zip_path, &preview.token, &[]).unwrap();
    assert_eq!(done.files, 4);
    let again = archive::backup_create(&project, &zip_path, &preview.token, &[]).unwrap_err();
    assert_eq!(again.code(), "archive.exists");

    fs::write(project.join("novo.txt"), "x").unwrap();
    let stale =
        archive::backup_create(&project, &dir.path().join("other.zip"), &preview.token, &[])
            .unwrap_err();
    assert_eq!(stale.code(), "archive.changed");
    assert!(!dir.path().join("other.zip").exists());

    let restore_to = dir.path().join("restaurado");
    fs::create_dir(&restore_to).unwrap();
    let check = archive::restore_preview(&zip_path).unwrap();
    assert!(check.problems.is_empty(), "{check:?}");
    assert_eq!(check.folder_name, "app-copia");
    // This app's ZIPs keep the project in one folder; restoring takes it
    // out, so the project is the new folder itself.
    assert_eq!(check.inner_folder.as_deref(), Some("app"));
    // `keys` stays as an empty folder: only the key file inside is left out.
    assert_eq!(
        check.top_level,
        [".env.example", "README.md", "docs", "keys", "src"]
    );
    assert_eq!(check.files, 4);
    let restored = archive::restore(&zip_path, &restore_to).unwrap();
    assert_eq!(
        restored,
        fs::canonicalize(&restore_to).unwrap().join("app-copia")
    );
    assert!(!restored.join("app").exists());
    let got = tree(&restored);
    let expected: Vec<&str> = vec![".env.example", "README.md", "docs/notas.md", "src/main.rs"];
    assert_eq!(got.keys().map(String::as_str).collect::<Vec<_>>(), expected);
    assert_eq!(got["src/main.rs"], b"fn main() {}\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&restored).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }

    let conflict = archive::restore(&zip_path, &restore_to).unwrap_err();
    assert_eq!(conflict.code(), "archive.conflict");
}

fn hostile(path: &Path, build: impl FnOnce(&mut zip::ZipWriter<File>)) {
    let mut writer = zip::ZipWriter::new(File::create(path).unwrap());
    build(&mut writer);
    writer.finish().unwrap();
}

fn problems(path: &Path) -> Vec<&'static str> {
    archive::restore_preview(path)
        .unwrap()
        .problems
        .iter()
        .map(|p| p.code)
        .collect()
}

#[test]
fn hostile_zips_are_refused_before_anything_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let options = SimpleFileOptions::default();
    type Build = Box<dyn FnOnce(&mut zip::ZipWriter<File>)>;
    let cases: Vec<(&str, Build, &str)> = vec![
        (
            "parent",
            Box::new(move |w| {
                w.start_file("../evil.txt", options).unwrap();
                w.write_all(b"x").unwrap();
            }),
            "unsafe_path",
        ),
        (
            "absolute",
            Box::new(move |w| {
                w.start_file("/tmp/evil.txt", options).unwrap();
                w.write_all(b"x").unwrap();
            }),
            "unsafe_path",
        ),
        (
            "backslash",
            Box::new(move |w| {
                w.start_file("a\\..\\..\\evil.txt", options).unwrap();
                w.write_all(b"x").unwrap();
            }),
            "unsafe_path",
        ),
        (
            "link",
            Box::new(move |w| {
                w.add_symlink("app/link", "/etc/passwd", options).unwrap();
            }),
            "link",
        ),
        (
            "duplicate",
            Box::new(move |w| {
                w.start_file("app/A.txt", options).unwrap();
                w.write_all(b"1").unwrap();
                w.start_file("app/a.txt", options).unwrap();
                w.write_all(b"2").unwrap();
            }),
            "duplicate",
        ),
        (
            "file-then-folder",
            Box::new(move |w| {
                w.start_file("app/x", options).unwrap();
                w.write_all(b"1").unwrap();
                w.start_file("app/x/y", options).unwrap();
                w.write_all(b"2").unwrap();
            }),
            "duplicate",
        ),
    ];
    for (name, build, expected) in cases {
        let path = dir.path().join(format!("{name}.zip"));
        hostile(&path, build);
        assert!(
            problems(&path).contains(&expected),
            "{name}: {:?}",
            problems(&path)
        );
        let target = dir.path().join(format!("out-{name}"));
        fs::create_dir(&target).unwrap();
        let error = archive::restore(&path, &target).unwrap_err();
        assert_eq!(error.code(), "archive.unsafe_zip", "{name}");
        assert_eq!(
            fs::read_dir(&target).unwrap().count(),
            0,
            "{name}: nothing written"
        );
    }
    assert!(!dir.path().join("evil.txt").exists());
}

#[test]
fn encrypted_entries_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("secret.zip");
    hostile(&path, |w| {
        w.start_file(
            "app/a.txt",
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        w.write_all(b"hello").unwrap();
    });
    // Sets the "encrypted" flag in the local and central headers.
    let mut bytes = fs::read(&path).unwrap();
    for signature in [[0x50, 0x4b, 0x03, 0x04], [0x50, 0x4b, 0x01, 0x02]] {
        let at = bytes.windows(4).position(|w| w == signature).unwrap();
        let flag = if signature[2] == 3 { at + 6 } else { at + 8 };
        bytes[flag] |= 1;
    }
    fs::write(&path, bytes).unwrap();
    assert_eq!(problems(&path), ["encrypted"]);
}

#[test]
fn zips_without_one_folder_are_restored_as_they_are() {
    let dir = tempfile::tempdir().unwrap();
    let options = SimpleFileOptions::default();
    // Files at the top, as a ZIP made from inside the folder has them.
    let flat = dir.path().join("plano.zip");
    hostile(&flat, |w| {
        w.start_file("README.md", options).unwrap();
        w.write_all(b"# plano\n").unwrap();
        w.add_directory("src/", options).unwrap();
        w.start_file("src/a.ts", options).unwrap();
        w.write_all(b"a\n").unwrap();
    });
    let check = archive::restore_preview(&flat).unwrap();
    assert_eq!(check.inner_folder, None);
    assert_eq!(check.top_level, ["README.md", "src"]);
    let restored = archive::restore(&flat, dir.path()).unwrap();
    assert_eq!(
        tree(&restored)
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["README.md", "src/a.ts"]
    );

    // One file and nothing else: the file is the content, not a folder.
    let single = dir.path().join("so-um.zip");
    hostile(&single, |w| {
        w.start_file("notas.txt", options).unwrap();
        w.write_all(b"n\n").unwrap();
    });
    let check = archive::restore_preview(&single).unwrap();
    assert_eq!(check.inner_folder, None);
    let restored = archive::restore(&single, dir.path()).unwrap();
    assert!(restored.join("notas.txt").is_file());

    // Two folders at the top stay two folders.
    let two = dir.path().join("dois.zip");
    hostile(&two, |w| {
        w.start_file("a/x.txt", options).unwrap();
        w.write_all(b"x\n").unwrap();
        w.start_file("b/y.txt", options).unwrap();
        w.write_all(b"y\n").unwrap();
    });
    let restored = archive::restore(&two, dir.path()).unwrap();
    assert!(restored.join("a/x.txt").is_file() && restored.join("b/y.txt").is_file());
}

#[test]
fn a_missing_zip_names_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("sumiu.zip");
    let error = archive::restore_preview(&missing).unwrap_err();
    assert_eq!(error.code(), "archive.not_found");
    assert!(error.to_string().contains("sumiu.zip"), "{error}");
}

#[test]
fn credentials_in_archived_files_are_pointed_out_and_can_be_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("loja");
    sample(&project);
    // A key pasted into a file the rules keep, on its third line.
    fs::write(
        project.join("src/config.js"),
        "const a = 1;\nconst b = 2;\nconst key = \"sk-proj-abcdefghijklmnopqrstuvwxyz012345\";\n",
    )
    .unwrap();
    // Binary files are not read as text.
    fs::write(
        project.join("logo.png"),
        b"\x89PNG\0\0sk-proj-abcdefghijklmnopqrstuvwxyz012345",
    )
    .unwrap();
    // `.env` is excluded by the rules, so it is not reported either.
    let preview = archive::backup_preview(&project).unwrap();
    assert_eq!(
        preview.secrets,
        [archive::SecretHit {
            path: "src/config.js".into(),
            line: 3
        }]
    );
    assert!(!preview.secrets_partial);

    let unknown = archive::backup_create(
        &project,
        &dir.path().join("x.zip"),
        &preview.token,
        &["../etc/passwd".to_string()],
    )
    .unwrap_err();
    assert_eq!(unknown.code(), "archive.unknown_file");
    assert!(!dir.path().join("x.zip").exists());

    let zip_path = dir.path().join("loja.zip");
    let done = archive::backup_create(
        &project,
        &zip_path,
        &preview.token,
        &["src/config.js".to_string()],
    )
    .unwrap();
    assert_eq!(done.files, preview.files - 1);
    let mut zip = zip::ZipArchive::new(fs::File::open(&zip_path).unwrap()).unwrap();
    assert!(zip.by_name("loja/src/config.js").is_err());
    assert!(zip.by_name("loja/logo.png").is_ok());
}

#[test]
fn large_files_are_not_scanned_and_the_preview_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("big");
    fs::create_dir_all(&project).unwrap();
    let mut text = "x".repeat(archive::SCAN_FILE_LIMIT as usize);
    text.push_str("\nghp_abcdefghijklmnopqrstuvwxyz0123456789\n");
    fs::write(project.join("dump.sql"), text).unwrap();
    let preview = archive::backup_preview(&project).unwrap();
    assert!(preview.secrets.is_empty());
    assert!(preview.secrets_partial);
}
