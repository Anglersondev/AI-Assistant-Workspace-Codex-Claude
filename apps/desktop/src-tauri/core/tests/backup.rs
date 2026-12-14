//! Backups and restores in temporary folders.

use std::fs;

use aiw_core::backup;

#[test]
fn snapshot_refuses_folders_and_links_and_records_missing_files() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, "{}").unwrap();
    let missing = dir.path().join("RTK.md");

    let snap = backup::snapshot(&[file.clone(), missing.clone(), file.clone()]).unwrap();
    assert_eq!(snap.len(), 2);
    assert_eq!(snap[0].content.as_deref(), Some(&b"{}"[..]));
    assert!(snap[1].content.is_none());

    assert!(backup::snapshot(&[dir.path().to_path_buf()]).is_err());
    #[cfg(unix)]
    {
        let link = dir.path().join("link.json");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(backup::snapshot(&[link]).is_err());
    }
}

#[test]
fn changed_since_sees_edits_creations_and_deletions() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a");
    let b = dir.path().join("b");
    fs::write(&a, "1").unwrap();
    let snap = backup::snapshot(&[a.clone(), b.clone()]).unwrap();
    assert!(backup::changed_since(&snap).is_empty());

    fs::write(&b, "new").unwrap();
    assert_eq!(backup::changed_since(&snap), vec![b.clone()]);
    fs::remove_file(&b).unwrap();
    fs::remove_file(&a).unwrap();
    assert_eq!(backup::changed_since(&snap), vec![a]);
}

#[test]
fn restore_puts_back_content_and_permissions_and_can_itself_be_undone() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("backups");
    let config = dir.path().join("Pasta com espaço");
    fs::create_dir(&config).unwrap();
    let kept = config.join("settings.json");
    let created = config.join("RTK.md");
    fs::write(&kept, "original\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&kept, fs::Permissions::from_mode(0o600)).unwrap();
    }

    let snap = backup::snapshot(&[kept.clone(), created.clone()]).unwrap();
    let id = backup::create(&root, "rtk-enable-claude", &["rtk".into()], &snap).unwrap();

    fs::write(&kept, "changed\n").unwrap();
    fs::write(&created, "# RTK\n").unwrap();

    let report = backup::restore(&root, &id).unwrap();
    assert_eq!(fs::read_to_string(&kept).unwrap(), "original\n");
    assert!(!created.exists());
    assert_eq!(report.restored, vec![kept.clone()]);
    assert_eq!(report.removed, vec![created.clone()]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&kept).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let stored = fs::metadata(root.join(&id).join("manifest.json"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(stored, 0o600);
        let folder = fs::metadata(root.join(&id)).unwrap().permissions().mode() & 0o777;
        assert_eq!(folder, 0o700);
    }

    // Undo the restore with the safety backup.
    backup::restore(&root, &report.safety_backup).unwrap();
    assert_eq!(fs::read_to_string(&kept).unwrap(), "changed\n");
    assert_eq!(fs::read_to_string(&created).unwrap(), "# RTK\n");
}

#[test]
fn list_is_newest_first_and_ids_cannot_escape_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("backups");
    let file = dir.path().join("f");
    fs::write(&file, "x").unwrap();
    let snap = backup::snapshot(&[file]).unwrap();
    let first = backup::create(&root, "one", &[], &snap).unwrap();
    let second = backup::create(&root, "one", &[], &snap).unwrap();
    assert_ne!(first, second);
    let ids: Vec<String> = backup::list(&root).into_iter().map(|b| b.id).collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0], second);

    for bad in ["../backups", "..", "", "a/b"] {
        assert!(backup::restore(&root, bad).is_err(), "{bad}");
    }
}
