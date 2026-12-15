//! Reading what version 1 left, in the formats its own code writes. The
//! files below copy what `ASSISTENTE-IA-MAC.command --app select / select-agent /
//! profile-save` and the Python panel's `State` wrote in a real run
//! (`docs/evidencias/fase-9.md`).

use std::fs;
use std::path::{Path, PathBuf};

use aiw_core::agents::Agent;
use aiw_core::agents::launch::WorkMode;
use aiw_core::migration::{self, Found, Inputs, Left, Places};
use aiw_core::projects::registry::{ImportItem, Profile, Registry};

mod support;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

struct V1 {
    _root: tempfile::TempDir,
    state: PathBuf,
    loja: PathBuf,
    blog: PathBuf,
    cafe: PathBuf,
    gone: PathBuf,
    parent: PathBuf,
}

fn prefs(state: &Path, project: &Path) -> PathBuf {
    state
        .join("projects")
        .join(migration::preference_key(project))
}

/// A state folder as version 1 leaves it, plus things it must never read.
fn v1() -> V1 {
    let root = tempfile::tempdir().unwrap();
    let base = root.path().to_path_buf();
    let parent = base.join("Projetos");
    let state = base.join("state");
    let (loja, blog, cafe, gone) = (
        parent.join("loja"),
        parent.join("blog"),
        parent.join("Café & Cia"),
        parent.join("antigo"),
    );
    for dir in [&loja, &blog, &cafe] {
        fs::create_dir_all(dir).unwrap();
    }
    let line = |p: &Path| format!("{}\n", p.display());
    write(
        &state.join("recents"),
        &[&blog, &loja, &cafe, &gone]
            .iter()
            .map(|p| line(p))
            .collect::<String>(),
    );
    write(&state.join("current"), &line(&blog));
    let desktop = serde_json::json!({
        "favorites": [loja.display().to_string(), cafe.display().to_string()],
        "parent": parent.display().to_string(),
        "language": "pt-BR",
        "avoid_overlap": true,
    });
    write(&state.join("desktop.json"), &desktop.to_string());
    let l = prefs(&state, &loja);
    write(&l.join("path"), &line(&loja));
    write(&l.join("tool"), "claude\n");
    write(&l.join("claude.model"), "\n");
    write(&l.join("claude.effort"), "high\n");
    write(&l.join("claude.mode"), "planejar\n");
    let b = prefs(&state, &blog);
    write(&b.join("path"), &line(&blog));
    write(&b.join("tool"), "codex\n");
    write(&b.join("codex.model"), "\n");
    write(&b.join("codex.mode"), "planejar\n");
    write(&b.join("checks.json"), r#"{"test": "npm test"}"#);
    write(&prefs(&state, &cafe).join("path"), &line(&cafe));
    // Left out, and said so.
    write(&state.join("usage").join("claude-123.txt"), "tokens=5\n");
    write(&state.join("rtk-off-codex"), "off\n");
    write(&state.join("opt-rtk-off"), "off\n");
    // Never opened: nothing of these may come out.
    write(
        &state.join("auth.json"),
        r#"{"OPENAI_API_KEY": "sk-proj-AAAAAAAAAAAAAAAAAAAAAAAAAAAA"}"#,
    );
    write(
        &state.join(".env"),
        "ANTHROPIC_API_KEY=sk-ant-BBBBBBBBBBBBBBBBBBBBBBBBBB\n",
    );
    V1 {
        _root: root,
        state,
        loja,
        blog,
        cafe,
        gone,
        parent,
    }
}

fn scan(v: &V1) -> Found {
    migration::scan(&Inputs {
        state_dirs: vec![v.state.clone()],
        mac_defaults: None,
    })
}

#[test]
fn reads_recents_favourites_folder_language_and_profiles() {
    let v = v1();
    let found = scan(&v);
    assert_eq!(found.sources, vec![v.state.display().to_string()]);
    let paths: Vec<&PathBuf> = found.projects.iter().map(|p| &p.path).collect();
    assert_eq!(
        paths,
        vec![&v.blog, &v.loja, &v.cafe, &v.gone],
        "order of `recents` kept"
    );
    let by = |p: &Path| found.projects.iter().find(|x| x.path == p).unwrap();

    let loja = by(&v.loja);
    assert!(loja.exists && loja.recent && loja.favorite);
    assert_eq!(
        loja.profile,
        Profile {
            agent: Some(Agent::Claude),
            model: None,
            effort: Some("high".into()),
            mode: Some(WorkMode::Plan),
            ..Profile::default()
        }
    );
    let blog = by(&v.blog);
    assert!(!blog.favorite);
    assert_eq!(blog.profile.agent, Some(Agent::Codex));
    assert_eq!(blog.profile.mode, Some(WorkMode::Plan));
    assert_eq!(
        by(&v.cafe).profile,
        Profile::default(),
        "a path file alone is no profile"
    );
    assert!(!by(&v.gone).exists, "missing folders are listed as missing");

    // Newest first, one second apart: the order survives in the new list.
    let times: Vec<u64> = found.projects.iter().map(|p| p.last_opened).collect();
    assert!(times.windows(2).all(|w| w[0] == w[1] + 1), "{times:?}");

    assert_eq!(found.parent.as_deref(), Some(v.parent.as_path()));
    assert_eq!(found.language.as_deref(), Some("pt-BR"));
    let left: Vec<(Left, usize)> = found.left_out.iter().map(|l| (l.what, l.count)).collect();
    assert_eq!(
        left,
        vec![
            (Left::UsageCache, 1),
            (Left::RtkSwitches, 2),
            (Left::ProjectChecks, 1),
            (Left::OtherOptions, 1),
        ]
    );
}

#[test]
fn credentials_next_to_the_state_are_never_read_or_reported() {
    let v = v1();
    let mut found = scan(&v);
    let text = serde_json::to_string(&found).unwrap();
    assert!(!text.contains("sk-"), "{text}");
    assert!(!text.contains("auth.json") && !text.contains(".env"));

    // A value that looks like a credential is dropped, even in a list of paths.
    let leaked = format!("/tmp/sk-ant-{}\n", "C".repeat(30));
    fs::write(
        v.state.join("recents"),
        format!("{leaked}{}\n", v.loja.display()),
    )
    .unwrap();
    found = scan(&v);
    assert_eq!(found.projects.iter().filter(|p| p.recent).count(), 1);
    assert!(!serde_json::to_string(&found).unwrap().contains("sk-ant"));
}

#[test]
fn models_and_efforts_are_plain_names_or_nothing() {
    let v = v1();
    let l = prefs(&v.state, &v.loja);
    fs::write(l.join("claude.model"), "opus; rm -rf ~\n").unwrap();
    fs::write(l.join("claude.effort"), "--dangerously\n").unwrap();
    let found = scan(&v);
    let loja = found.projects.iter().find(|p| p.path == v.loja).unwrap();
    assert_eq!(loja.profile.model, None);
    assert_eq!(loja.profile.effort, None);
    assert_eq!(loja.profile.agent, Some(Agent::Claude));
}

#[test]
fn the_project_tool_file_gives_the_agent_when_the_state_has_none() {
    let v = v1();
    write(&v.cafe.join(".assistente-ia").join("tool"), "codex\n");
    let found = scan(&v);
    let cafe = found.projects.iter().find(|p| p.path == v.cafe).unwrap();
    assert_eq!(cafe.profile.agent, Some(Agent::Codex));
    assert_eq!(cafe.profile.model, None);
}

#[test]
fn an_empty_or_unrelated_folder_finds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("notes.txt"), "hello").unwrap();
    let found = migration::scan(&Inputs {
        state_dirs: vec![dir.path().to_path_buf(), dir.path().join("missing")],
        mac_defaults: None,
    });
    assert!(found.is_empty());
    assert!(found.sources.is_empty());
}

#[cfg(unix)]
#[test]
fn links_are_not_followed() {
    let v = v1();
    let elsewhere = v.state.parent().unwrap().join("elsewhere");
    fs::write(&elsewhere, format!("{}\n", v.loja.display())).unwrap();
    fs::remove_file(v.state.join("recents")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, v.state.join("recents")).unwrap();
    let found = scan(&v);
    assert!(found.projects.iter().all(|p| !p.recent));
}

const MAC_EXPORT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>NSWindow Frame main</key>
	<string>100 100 900 600 0 0 1440 875 </string>
	<key>avoidDoubleCompression</key>
	<true/>
	<key>groupNewProjectsByAgent</key>
	<false/>
	<key>lastAppCheck</key>
	<real>787654321.5</real>
	<key>pinnedProjects</key>
	<string>/Users/ana/Projetos/Caf&#233; &amp; Cia
/Users/ana/Projetos/loja</string>
	<key>projectParent</key>
	<string>/Users/ana/Projetos</string>
	<key>recentWindows</key>
	<array>
		<dict>
			<key>projectParent</key>
			<string>/nested/should/not/count</string>
		</dict>
	</array>
</dict>
</plist>
"#;

#[test]
fn mac_preferences_give_pins_and_the_default_folder() {
    let prefs = migration::parse_mac_defaults(MAC_EXPORT);
    assert_eq!(prefs.project_parent.as_deref(), Some("/Users/ana/Projetos"));
    assert_eq!(
        prefs.pinned,
        vec!["/Users/ana/Projetos/Café & Cia", "/Users/ana/Projetos/loja"]
    );
    assert_eq!(prefs.other_keys, 5);
    assert_eq!(
        migration::parse_mac_defaults("not a plist"),
        Default::default()
    );
}

#[test]
fn mac_pins_become_favourites() {
    let v = v1();
    let xml = MAC_EXPORT
        .replace(
            "/Users/ana/Projetos/Caf&#233; &amp; Cia",
            &v.blog.display().to_string(),
        )
        .replace("/Users/ana/Projetos/loja", &v.gone.display().to_string());
    let found = migration::scan(&Inputs {
        state_dirs: vec![v.state.clone()],
        mac_defaults: Some(xml),
    });
    assert!(
        found
            .sources
            .iter()
            .any(|s| s == "macOS: dev.anglerson.assistente-ia")
    );
    let blog = found.projects.iter().find(|p| p.path == v.blog).unwrap();
    assert!(blog.favorite && blog.recent);
}

#[test]
fn candidate_folders_follow_each_front_end_of_version_1() {
    let home = PathBuf::from("/home/ana");
    let mac = migration::candidate_dirs(&Places {
        os: "macos",
        home: Some(PathBuf::from("/Users/ana")),
        ..Places::default()
    });
    assert_eq!(
        mac,
        vec![
            PathBuf::from("/Users/ana/Library/Application Support/Assistente IA Mac"),
            PathBuf::from("/Users/ana/.local/state/assistente-ia"),
        ]
    );
    let linux = migration::candidate_dirs(&Places {
        os: "linux",
        home: Some(home.clone()),
        xdg_state_home: Some(PathBuf::from("/data/state")),
        override_dir: Some(PathBuf::from("/custom")),
        ..Places::default()
    });
    assert_eq!(
        linux,
        vec![
            PathBuf::from("/custom"),
            PathBuf::from("/data/state/assistente-ia")
        ]
    );
    let windows = migration::candidate_dirs(&Places {
        os: "windows",
        home: Some(home),
        local_app_data: Some(PathBuf::from("C:/Users/ana/AppData/Local")),
        ..Places::default()
    });
    assert_eq!(
        windows,
        vec![PathBuf::from("C:/Users/ana/AppData/Local/Assistente IA")]
    );
}

#[test]
fn preference_folders_are_named_as_version_1_named_them() {
    // `printf '%s' /root/p9/home/Projetos/loja | sha256sum`, and the folder
    // the real version 1 created for that project.
    assert_eq!(
        migration::preference_key(Path::new("/root/p9/home/Projetos/loja")),
        "d3df71c0ae6e0fd34229672d8ba67d7b084121e281b590adca938ff441bb0017"
    );
}

#[test]
fn import_adds_new_projects_and_never_overrides_the_new_app() {
    let v = v1();
    let found = scan(&v);
    let data = tempfile::tempdir().unwrap();
    let registry = Registry::new(data.path().join("projects.json"));
    // Already in the new app, with its own profile.
    registry.open(&v.loja).unwrap();
    let own = Profile {
        agent: Some(Agent::Codex),
        ..Profile::default()
    };
    let loja = aiw_core::projects::registry::canonical_folder(&v.loja).unwrap();
    registry.set_profile(&loja, own.clone()).unwrap();

    let chosen = vec![v.blog.clone(), v.loja.clone(), v.cafe.clone()];
    let items = migration::selection(&found, &chosen, true).unwrap();
    let done = registry.import(&items).unwrap();
    assert_eq!(
        (
            done.added,
            done.already_listed,
            done.missing,
            done.over_limit
        ),
        (2, 1, 0, 0)
    );
    assert_eq!(
        done.favorites, 2,
        "loja became a favourite, Café & Cia came as one"
    );
    assert_eq!(done.profiles, 1, "only blog had a profile to take");

    let list = registry.list().unwrap();
    let get = |p: &Path| {
        let c = aiw_core::projects::registry::canonical_folder(p).unwrap();
        list.iter()
            .find(|e| e.entry.path == c)
            .unwrap()
            .entry
            .clone()
    };
    assert_eq!(get(&v.loja).profile, own, "the new app's profile stays");
    assert!(get(&v.loja).favorite);
    assert_eq!(get(&v.blog).profile.agent, Some(Agent::Codex));
    assert_eq!(get(&v.cafe).name, "Café & Cia");

    // Again: nothing new.
    let again = registry.import(&items).unwrap();
    assert_eq!(
        (
            again.added,
            again.already_listed,
            again.favorites,
            again.profiles
        ),
        (0, 3, 0, 0)
    );
}

#[test]
fn profiles_can_be_left_behind() {
    let v = v1();
    let found = scan(&v);
    let items = migration::selection(&found, std::slice::from_ref(&v.blog), false).unwrap();
    assert_eq!(items[0].profile, Profile::default());
}

#[test]
fn a_choice_the_scan_no_longer_sees_stops_the_import() {
    let v = v1();
    let found = scan(&v);
    for path in [v.gone.clone(), PathBuf::from("/never/listed")] {
        let error = migration::selection(&found, &[path], true).unwrap_err();
        assert_eq!(error.code(), "migration.changed");
    }
}

#[test]
fn the_list_keeps_twenty_recents_and_says_how_many_did_not_fit() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::new(root.path().join("projects.json"));
    let items: Vec<ImportItem> = (0..23)
        .map(|i| {
            let path = root.path().join(format!("p{i}"));
            fs::create_dir(&path).unwrap();
            ImportItem {
                path,
                favorite: i == 22,
                last_opened: 1000 - i,
                profile: Profile::default(),
            }
        })
        .collect();
    let done = registry.import(&items).unwrap();
    assert_eq!(done.added, 23);
    assert_eq!(done.over_limit, 2, "20 recents plus the favourite");
    assert_eq!(registry.list().unwrap().len(), 21);
}

#[test]
fn mac_preferences_are_read_with_defaults_export_to_standard_output() {
    let bin = support::FakeBin::new();
    let defaults = bin.install(
        "defaults",
        serde_json::json!({
            "rules": [{ "args": ["export", "dev.anglerson.assistente-ia", "-"], "stdout": MAC_EXPORT }],
            "default": { "code": 1, "stderr": "Domain does not exist" }
        }),
    );
    let xml = migration::read_mac_defaults(&defaults).expect("xml");
    assert_eq!(migration::parse_mac_defaults(&xml).pinned.len(), 2);
    assert_eq!(bin.calls("defaults").len(), 1);

    let missing = bin.install(
        "defaults2",
        serde_json::json!({ "rules": [], "default": { "code": 1, "stderr": "Domain does not exist" } }),
    );
    assert_eq!(migration::read_mac_defaults(&missing), None);
}
