//! Technologies and usual commands, read only from known manifest files
//! (version 1's `detect`). Nothing is run; commands are suggestions the
//! person reviews.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Detected {
    /// Folder (relative, `/`) where the manifests were found; empty for the root.
    pub folder: String,
    pub technologies: Vec<String>,
    /// test, build, lint, typecheck, dev → command.
    pub commands: BTreeMap<String, String>,
}

fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

fn text(path: &Path) -> String {
    match fs::metadata(path) {
        Ok(m) if m.len() <= 1024 * 1024 => fs::read_to_string(path).unwrap_or_default(),
        _ => String::new(),
    }
}

fn any_with_extension(dir: &Path, extensions: &[&str]) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            extensions.iter().any(|ext| name.ends_with(ext)) && regular(&e.path())
        })
    })
}

fn has_script(package: &str, script: &str) -> bool {
    let needle = format!("\"{script}\"");
    package
        .match_indices(&needle)
        .any(|(i, _)| package[i + needle.len()..].trim_start().starts_with(':'))
}

pub fn detect_folder(dir: &Path) -> Detected {
    let mut found = Detected::default();
    let techs = &mut found.technologies;
    let commands = &mut found.commands;
    let runner = if regular(&dir.join("bun.lockb")) || regular(&dir.join("bun.lock")) {
        "bun"
    } else if regular(&dir.join("yarn.lock")) {
        "yarn"
    } else if regular(&dir.join("pnpm-lock.yaml")) {
        "pnpm"
    } else {
        "npm"
    };
    let package_path = dir.join("package.json");
    if regular(&package_path) {
        let package = text(&package_path);
        techs.push("Node.js".into());
        for (name, label) in [
            ("\"next\"", "Next.js"),
            ("\"react\"", "React"),
            ("\"vue\"", "Vue"),
            ("\"svelte\"", "Svelte"),
        ] {
            if package.contains(name) {
                techs.push(label.into());
            }
        }
        if regular(&dir.join("tsconfig.json")) || package.contains("\"typescript\"") {
            techs.push("TypeScript".into());
        }
        for script in ["test", "build", "lint", "typecheck", "type-check", "dev"] {
            if !has_script(&package, script) {
                continue;
            }
            let (kind, command) = match script {
                "test" if runner == "npm" => ("test", "npm test".to_string()),
                "test" => ("test", format!("{runner} test")),
                "typecheck" | "type-check" => ("typecheck", format!("{runner} run {script}")),
                other => (other, format!("{runner} run {other}")),
            };
            commands.insert(kind.into(), command);
        }
    }
    if ["pyproject.toml", "requirements.txt", "setup.py"]
        .iter()
        .any(|n| regular(&dir.join(n)))
    {
        techs.push("Python".into());
        if dir.join("tests").is_dir()
            || regular(&dir.join("pytest.ini"))
            || text(&dir.join("pyproject.toml")).contains("pytest")
        {
            commands
                .entry("test".into())
                .or_insert_with(|| "python3 -m pytest".into());
        }
    }
    type Manifest = (
        &'static str,
        &'static str,
        &'static [(&'static str, &'static str)],
    );
    let manifests: [Manifest; 3] = [
        (
            "Cargo.toml",
            "Rust",
            &[
                ("test", "cargo test"),
                ("build", "cargo build"),
                ("lint", "cargo clippy"),
            ],
        ),
        (
            "go.mod",
            "Go",
            &[
                ("test", "go test ./..."),
                ("build", "go build ./..."),
                ("lint", "go vet ./..."),
            ],
        ),
        (
            "Package.swift",
            "Swift",
            &[("test", "swift test"), ("build", "swift build")],
        ),
    ];
    for (manifest, tech, found_commands) in manifests {
        if regular(&dir.join(manifest)) {
            techs.push(tech.into());
            for (kind, command) in found_commands {
                commands
                    .entry((*kind).into())
                    .or_insert_with(|| (*command).into());
            }
        }
    }
    let xcode = fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.file_name().to_string_lossy().ends_with(".xcodeproj"))
    });
    if xcode {
        techs.push("Xcode".into());
    }
    if any_with_extension(dir, &[".sln", ".csproj"]) {
        techs.push("C# / .NET".into());
        commands
            .entry("test".into())
            .or_insert_with(|| "dotnet test".into());
        commands
            .entry("build".into())
            .or_insert_with(|| "dotnet build".into());
    }
    if regular(&dir.join("composer.json")) {
        techs.push("PHP".into());
        if has_script(&text(&dir.join("composer.json")), "test") {
            commands
                .entry("test".into())
                .or_insert_with(|| "composer test".into());
        }
    }
    let plugin = fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            e.file_name().to_string_lossy().ends_with(".php")
                && regular(&e.path())
                && text(&e.path()).lines().any(|l| {
                    l.trim_start()
                        .trim_start_matches('*')
                        .trim_start()
                        .starts_with("Plugin Name:")
                })
        })
    });
    let theme = text(&dir.join("style.css"))
        .lines()
        .any(|l| l.trim_start().starts_with("Theme Name:"));
    if regular(&dir.join("wp-config.php")) || dir.join("wp-content").is_dir() || plugin || theme {
        techs.push("WordPress".into());
    }
    if !regular(&package_path) && any_with_extension(dir, &[".html"]) {
        techs.push("HTML/CSS/JavaScript".into());
    }
    found
}

/// The root first; otherwise the first folder (one level, then the code
/// folder's subfolders) with a known manifest.
pub fn detect_project(project: &Path, code_folder: &str) -> Detected {
    let root = detect_folder(project);
    if !root.technologies.is_empty() {
        return root;
    }
    let list = |dir: &Path| -> Vec<std::path::PathBuf> {
        let mut out: Vec<_> = fs::read_dir(dir)
            .map(|e| e.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        out.sort();
        out
    };
    let mut candidates = list(project);
    let code = project.join(code_folder);
    if fs::symlink_metadata(&code).is_ok_and(|m| m.is_dir()) {
        candidates.extend(list(&code));
    }
    for dir in candidates {
        let Ok(meta) = fs::symlink_metadata(&dir) else {
            continue;
        };
        if !meta.is_dir() {
            continue;
        }
        let relative = super::safe::relative_text(project, &dir);
        if relative
            .split('/')
            .any(|p| p.starts_with('.') || p == "node_modules")
        {
            continue;
        }
        let mut found = detect_folder(&dir);
        if !found.technologies.is_empty() {
            found.folder = relative;
            return found;
        }
    }
    Detected::default()
}
