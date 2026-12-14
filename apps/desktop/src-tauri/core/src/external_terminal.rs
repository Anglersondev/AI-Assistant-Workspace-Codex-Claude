//! Opening an agent session in the system's own terminal app (Terminal on
//! macOS) instead of the app's built-in terminal.
//!
//! Linux and Windows terminals take the program and its arguments as a list.
//! Terminal on macOS only runs a shell command, so the app writes a small
//! `sh` script in its private data folder, with every value quoted by
//! `sh_quote`, and the script deletes itself when it starts (D-20). A chosen
//! Terminal profile is applied with a fixed AppleScript that receives the
//! script path and the profile name as arguments, never as code.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::agents::launch::LaunchSpec;
use crate::process::{self, Invocation};
use crate::{CoreError, Result};

/// The terminal app that sessions can open in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Terminal (Apple), `/System/Applications/Utilities/Terminal.app`.
    MacTerminal,
    GnomeTerminal,
    Konsole,
    Xfce,
    Xterm,
    /// A new console window (Windows Terminal when it is the system default).
    WindowsConsole,
}

impl Kind {
    pub fn display_name(self) -> &'static str {
        match self {
            Kind::MacTerminal => "Terminal",
            Kind::GnomeTerminal => "GNOME Terminal",
            Kind::Konsole => "Konsole",
            Kind::Xfce => "Xfce Terminal",
            Kind::Xterm => "XTerm",
            Kind::WindowsConsole => "Windows console",
        }
    }

    /// Whether the person can pick a Terminal profile (macOS only).
    pub fn has_profiles(self) -> bool {
        self == Kind::MacTerminal
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ExternalTerminal {
    pub kind: Kind,
    pub name: &'static str,
    pub has_profiles: bool,
}

/// The program and arguments that open the terminal window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opener {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: Option<PathBuf>,
    /// Variables for the new console on Windows. On Linux they travel in the
    /// argument list (`env NAME=value …`) and on macOS in the script, because
    /// those terminals do not always hand their own environment to the child.
    pub env: Vec<(OsString, OsString)>,
}

/// Names a session variable may have: letters, digits and `_`, not starting
/// with a digit. Anything else is refused before a terminal opens.
pub fn valid_env_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

const LINUX_TERMINALS: [(Kind, &str); 4] = [
    (Kind::GnomeTerminal, "gnome-terminal"),
    (Kind::Konsole, "konsole"),
    (Kind::Xfce, "xfce4-terminal"),
    (Kind::Xterm, "xterm"),
];

/// The system terminal this computer has, if any.
pub fn detect() -> Option<(Kind, PathBuf)> {
    if cfg!(target_os = "macos") {
        let open = PathBuf::from("/usr/bin/open");
        return open.exists().then_some((Kind::MacTerminal, open));
    }
    if cfg!(windows) {
        // The agent's own program is started in a new console window.
        return Some((Kind::WindowsConsole, PathBuf::new()));
    }
    LINUX_TERMINALS
        .iter()
        .find_map(|(kind, name)| process::find_program(name).map(|path| (*kind, path)))
}

pub fn describe() -> Option<ExternalTerminal> {
    detect().map(|(kind, _)| ExternalTerminal {
        kind,
        name: kind.display_name(),
        has_profiles: kind.has_profiles(),
    })
}

/// POSIX single quoting: the only character to treat is the quote itself.
pub fn sh_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// The `sh` script Terminal runs on macOS. It removes itself first (the open
/// file stays readable), uses the app's `PATH` so the same programs are
/// found, enters the project folder and replaces itself with the agent.
pub fn mac_script(spec: &LaunchSpec, path_env: Option<&OsStr>) -> String {
    let mut script = String::from("#!/bin/sh\nrm -f -- \"$0\"\n");
    if let Some(path) = path_env.and_then(OsStr::to_str) {
        script.push_str(&format!("PATH={}\nexport PATH\n", sh_quote(path)));
    }
    for (name, value) in spec.env.iter().filter(|(n, _)| valid_env_name(n)) {
        script.push_str(&format!("{name}={}\nexport {name}\n", sh_quote(value)));
    }
    script.push_str(&format!(
        "cd {} || exit 1\nexec",
        sh_quote(&spec.cwd.to_string_lossy())
    ));
    for part in std::iter::once(spec.program.to_string_lossy().into_owned())
        .chain(spec.args.iter().cloned())
    {
        script.push(' ');
        script.push_str(&sh_quote(&part));
    }
    script.push('\n');
    script
}

/// Fixed AppleScript: opens a Terminal window running the script and applies
/// the chosen profile. Values arrive only through `argv`.
const APPLY_PROFILE: [&str; 7] = [
    "on run argv",
    "tell application \"Terminal\"",
    "activate",
    "set newTab to do script (\"exec /bin/sh \" & quoted form of (item 1 of argv))",
    "set current settings of newTab to settings set (item 2 of argv)",
    "end tell",
    "end run",
];

/// Fixed AppleScript that lists Terminal's profiles, one per line.
const LIST_PROFILES: [&str; 4] = [
    "tell application \"Terminal\"",
    "set AppleScript's text item delimiters to linefeed",
    "return (name of every settings set) as text",
    "end tell",
];

/// How to open `spec` in `kind`. `script` is the macOS script file.
pub fn opener(
    kind: Kind,
    program: &Path,
    spec: &LaunchSpec,
    script: Option<&Path>,
    profile: Option<&str>,
) -> Opener {
    let os = |s: &str| OsString::from(s);
    // `env NAME=value program args…`: still one argument per value.
    let rest = || {
        let prefix: Vec<OsString> = if spec.env.is_empty() {
            Vec::new()
        } else {
            std::iter::once(os("/usr/bin/env"))
                .chain(spec.env.iter().map(|(n, v)| os(&format!("{n}={v}"))))
                .collect()
        };
        prefix
            .into_iter()
            .chain(std::iter::once(spec.program.clone().into_os_string()))
            .chain(spec.args.iter().map(OsString::from))
            .collect::<Vec<_>>()
    };
    match kind {
        Kind::MacTerminal => {
            let script = script.map(|p| p.as_os_str().to_owned()).unwrap_or_default();
            match profile {
                Some(profile) => {
                    let mut args = Vec::new();
                    for line in APPLY_PROFILE {
                        args.push(os("-e"));
                        args.push(os(line));
                    }
                    args.push(script);
                    args.push(os(profile));
                    Opener {
                        program: PathBuf::from("/usr/bin/osascript"),
                        args,
                        cwd: None,
                        env: Vec::new(),
                    }
                }
                None => Opener {
                    program: program.to_path_buf(),
                    args: vec![os("-a"), os("Terminal"), script],
                    cwd: None,
                    env: Vec::new(),
                },
            }
        }
        Kind::GnomeTerminal => {
            let mut working = OsString::from("--working-directory=");
            working.push(spec.cwd.as_os_str());
            let mut args = vec![working, os("--")];
            args.extend(rest());
            Opener {
                program: program.to_path_buf(),
                args,
                cwd: Some(spec.cwd.clone()),
                env: Vec::new(),
            }
        }
        Kind::Konsole => {
            let mut args = vec![os("--workdir"), spec.cwd.clone().into_os_string(), os("-e")];
            args.extend(rest());
            Opener {
                program: program.to_path_buf(),
                args,
                cwd: Some(spec.cwd.clone()),
                env: Vec::new(),
            }
        }
        Kind::Xfce => {
            let mut working = OsString::from("--working-directory=");
            working.push(spec.cwd.as_os_str());
            let mut args = vec![working, os("-x")];
            args.extend(rest());
            Opener {
                program: program.to_path_buf(),
                args,
                cwd: Some(spec.cwd.clone()),
                env: Vec::new(),
            }
        }
        Kind::Xterm => {
            let mut args = vec![os("-e")];
            args.extend(rest());
            Opener {
                program: program.to_path_buf(),
                args,
                cwd: Some(spec.cwd.clone()),
                env: Vec::new(),
            }
        }
        Kind::WindowsConsole => Opener {
            program: spec.program.clone(),
            args: spec.args.iter().map(OsString::from).collect(),
            cwd: Some(spec.cwd.clone()),
            env: spec.env.iter().map(|(n, v)| (os(n), os(v))).collect(),
        },
    }
}

/// Writes the macOS script into `folder` (created private), removing
/// leftovers older than a day, and returns its path.
pub fn write_script(folder: &Path, spec: &LaunchSpec, path_env: Option<&OsStr>) -> Result<PathBuf> {
    fs::create_dir_all(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
    }
    let now = SystemTime::now();
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .is_some_and(|age| age > Duration::from_secs(24 * 3600));
            if old {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    let stamp = now
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = folder.join(format!("session-{stamp}.command"));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o700);
    }
    let mut file = options.open(&path)?;
    file.write_all(mac_script(spec, path_env).as_bytes())?;
    Ok(path)
}

/// Opens the session in the system terminal. Returns once the terminal app
/// has been started; the agent then runs there, outside the app.
pub fn open(spec: &LaunchSpec, profile: Option<&str>, scripts: &Path) -> Result<Kind> {
    if let Some((name, _)) = spec.env.iter().find(|(n, _)| !valid_env_name(n)) {
        return Err(CoreError::Tool {
            program: "terminal".into(),
            detail: format!("invalid variable name: {name}"),
        });
    }
    if !spec.env.is_empty() && spec.program.to_string_lossy().contains('=') {
        return Err(CoreError::Tool {
            program: "terminal".into(),
            detail: "program path contains '='".into(),
        });
    }
    let (kind, program) = detect().ok_or(CoreError::NoTerminal)?;
    let script = match kind {
        Kind::MacTerminal => Some(write_script(
            scripts,
            spec,
            std::env::var_os("PATH").as_deref(),
        )?),
        _ => None,
    };
    let opener = opener(kind, &program, spec, script.as_deref(), profile);
    spawn_detached(kind, &opener)?;
    Ok(kind)
}

fn spawn_detached(kind: Kind, opener: &Opener) -> Result<()> {
    let mut command = std::process::Command::new(&opener.program);
    command
        .args(&opener.args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Some(cwd) = &opener.cwd {
        command.current_dir(cwd);
    }
    command.envs(opener.env.iter().map(|(n, v)| (n, v)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        if kind == Kind::WindowsConsole {
            command.creation_flags(CREATE_NEW_CONSOLE);
        }
    }
    let _ = kind;
    let mut child = command.spawn().map_err(|source| CoreError::Spawn {
        program: opener.program.display().to_string(),
        source,
    })?;
    // Reap the opener when it exits so no zombie process is left behind.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Terminal's profile names on macOS. The first call makes macOS ask the
/// person to allow the app to control Terminal.
pub fn mac_profiles() -> Result<Vec<String>> {
    let mut call = Invocation::new("/usr/bin/osascript").timeout(Duration::from_secs(20));
    for line in LIST_PROFILES {
        call = call.arg("-e").arg(line);
    }
    let out = process::run(&call)?;
    if !out.success() {
        return Err(CoreError::Tool {
            program: "osascript".into(),
            detail: out.stderr.trim().to_string(),
        });
    }
    Ok(out
        .stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> LaunchSpec {
        LaunchSpec {
            program: PathBuf::from("/opt/homebrew/bin/codex"),
            args: vec![
                "--cd".into(),
                "/Users/ana/Projeto com espaço & 'aspas'".into(),
                "Explique $(rm -rf ~) e `id`; \"ok\"".into(),
            ],
            cwd: PathBuf::from("/Users/ana/Projeto com espaço & 'aspas'"),
            env: Vec::new(),
        }
    }

    #[test]
    fn quoting_survives_every_shell_character() {
        assert_eq!(sh_quote("plain"), "'plain'");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
        assert_eq!(sh_quote(""), "''");
    }

    /// The script, run by a real `sh`, must hand the agent exactly the
    /// arguments the app planned: nothing expanded, split or executed.
    #[cfg(unix)]
    #[test]
    fn a_real_shell_passes_the_arguments_unchanged() {
        let folder = tempfile::tempdir().unwrap();
        let project = folder.path().join("Projeto com espaço & 'aspas'");
        fs::create_dir_all(&project).unwrap();
        let echo = folder.path().join("print-args");
        fs::write(
            &echo,
            "#!/bin/sh\npwd\nfor a in \"$@\"; do printf '[%s]\\n' \"$a\"; done\n",
        )
        .unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&echo, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let mut spec = spec();
        spec.program = echo;
        spec.cwd = project.clone();
        spec.args[1] = project.display().to_string();
        let script = write_script(
            &folder.path().join("launch"),
            &spec,
            Some(OsStr::new("/usr/bin:/bin")),
        )
        .unwrap();
        let out = std::process::Command::new("/bin/sh") // test-only: shell quoting regression
            .arg(&script)
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        let expected = format!(
            "{}\n[--cd]\n[{}]\n[Explique $(rm -rf ~) e `id`; \"ok\"]\n",
            project.display(),
            project.display()
        );
        assert_eq!(text, expected);
        // The script removed itself.
        assert!(!script.exists());
    }

    #[test]
    fn openers_pass_arguments_as_a_list() {
        let spec = spec();
        let strings = |o: &Opener| {
            o.args
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };

        let gnome = opener(
            Kind::GnomeTerminal,
            Path::new("/usr/bin/gnome-terminal"),
            &spec,
            None,
            None,
        );
        assert_eq!(
            strings(&gnome),
            [
                "--working-directory=/Users/ana/Projeto com espaço & 'aspas'",
                "--",
                "/opt/homebrew/bin/codex",
                "--cd",
                "/Users/ana/Projeto com espaço & 'aspas'",
                "Explique $(rm -rf ~) e `id`; \"ok\""
            ]
        );
        let xterm = opener(Kind::Xterm, Path::new("/usr/bin/xterm"), &spec, None, None);
        assert_eq!(strings(&xterm)[0], "-e");
        assert_eq!(xterm.cwd.as_deref(), Some(spec.cwd.as_path()));
        let konsole = opener(
            Kind::Konsole,
            Path::new("/usr/bin/konsole"),
            &spec,
            None,
            None,
        );
        assert_eq!(
            strings(&konsole)[..3],
            ["--workdir", "/Users/ana/Projeto com espaço & 'aspas'", "-e"]
        );
        let xfce = opener(
            Kind::Xfce,
            Path::new("/usr/bin/xfce4-terminal"),
            &spec,
            None,
            None,
        );
        assert_eq!(strings(&xfce)[1], "-x");

        let mac = opener(
            Kind::MacTerminal,
            Path::new("/usr/bin/open"),
            &spec,
            Some(Path::new("/d/s.command")),
            None,
        );
        assert_eq!(strings(&mac), ["-a", "Terminal", "/d/s.command"]);

        // With a profile: the AppleScript text is fixed; the profile is an argument.
        let profile = "Pro\" & do shell script \"id";
        let styled = opener(
            Kind::MacTerminal,
            Path::new("/usr/bin/open"),
            &spec,
            Some(Path::new("/d/s.command")),
            Some(profile),
        );
        let args = strings(&styled);
        assert_eq!(styled.program, PathBuf::from("/usr/bin/osascript"));
        assert_eq!(args.last().map(String::as_str), Some(profile));
        assert_eq!(args[args.len() - 2], "/d/s.command");
        assert!(args.iter().filter(|a| a.contains("Pro")).count() == 1);
    }

    /// An account's folder reaches the agent in every terminal, quoted.
    #[cfg(unix)]
    #[test]
    fn account_variables_reach_the_agent() {
        let folder = tempfile::tempdir().unwrap();
        let show = folder.path().join("show-env");
        fs::write(
            &show,
            "#!/bin/sh\nprintf '[%s]\\n' \"$CLAUDE_CONFIG_DIR\"\n",
        )
        .unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&show, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let odd = "/Users/ana/.claude-empresa 'a' $(id)";
        let mut spec = spec();
        spec.program = show;
        spec.cwd = folder.path().to_path_buf();
        spec.args.clear();
        spec.env = vec![("CLAUDE_CONFIG_DIR".into(), odd.into())];
        let script = write_script(&folder.path().join("launch"), &spec, None).unwrap();
        let out = std::process::Command::new("/bin/sh") // test-only: shell quoting regression
            .arg(&script)
            .env_remove("CLAUDE_CONFIG_DIR")
            .output()
            .unwrap();
        assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("[{odd}]\n"));

        let xterm = opener(Kind::Xterm, Path::new("/usr/bin/xterm"), &spec, None, None);
        let args: Vec<String> = xterm
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args[..3],
            ["-e", "/usr/bin/env", &format!("CLAUDE_CONFIG_DIR={odd}")]
        );

        let windows = opener(Kind::WindowsConsole, Path::new("x"), &spec, None, None);
        assert_eq!(windows.env.len(), 1);

        spec.env = vec![("BAD NAME".into(), "x".into())];
        assert!(!mac_script(&spec, None).contains("BAD"));
        assert!(!valid_env_name("1X") && valid_env_name("CODEX_HOME"));
    }
}
