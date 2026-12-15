//! The Diagnostics page: each agent's own health check, the system the app
//! runs on, and a report that can be shared without giving anything away.
//!
//! - Codex: `codex doctor --json`, "a redacted machine-readable report"
//!   (`codex doctor --help`, 0.177.4). Its exit code is 1 whenever one check
//!   fails, so only the JSON is read.
//! - Claude Code: `claude doctor` (2.1.347) prints plain text when it has no
//!   terminal. It "reads settings files in the current directory without a
//!   trust prompt", so both run from the home folder, never from a project.
//!
//! Both contact their provider to test the network; they run only when the
//! person presses the button. The report is built here and cleaned in one
//! last pass ([`sanitize`]): credentials, e-mail addresses and the home
//! folder never leave the machine in it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{CoreError, Result};
use crate::process::{self, Invocation};
use crate::secrets;
use crate::tools::{Probe, ProbeState};

const CODEX_TIMEOUT: Duration = Duration::from_secs(90);
const CLAUDE_TIMEOUT: Duration = Duration::from_secs(60);

// ---------------------------------------------------------------------------
// System

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemInfo {
    /// `macos`, `linux` or `windows`.
    pub os: String,
    /// `aarch64`, `x86_64`…
    pub arch: String,
    /// "macOS 27.0 (27A123)", "Ubuntu 24.04.3 LTS"; `None` when unreadable.
    pub os_version: Option<String>,
}

/// The `PRETTY_NAME` of an `/etc/os-release` file.
pub fn pretty_name(os_release: &str) -> Option<String> {
    os_release.lines().find_map(|line| {
        let value = line.strip_prefix("PRETTY_NAME=")?.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        (!value.is_empty()).then(|| value.to_string())
    })
}

pub fn system_info() -> SystemInfo {
    SystemInfo {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        os_version: os_version(),
    }
}

#[cfg(target_os = "macos")]
fn os_version() -> Option<String> {
    let read = |flag: &str| {
        process::run(
            &Invocation::new("/usr/bin/sw_vers")
                .arg(flag)
                .timeout(Duration::from_secs(5)),
        )
        .ok()
        .filter(|o| o.success())
        .map(|o| o.stdout.trim().to_string())
        .filter(|v| !v.is_empty())
    };
    let version = read("-productVersion")?;
    Some(match read("-buildVersion") {
        Some(build) => format!("macOS {version} ({build})"),
        None => format!("macOS {version}"),
    })
}

#[cfg(target_os = "linux")]
fn os_version() -> Option<String> {
    ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
        .and_then(|text| pretty_name(&text))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn os_version() -> Option<String> {
    None
}

/// Where the doctors run: the home folder, so no project's settings are read.
pub fn neutral_dir() -> Option<PathBuf> {
    dirs::home_dir().or_else(|| crate::paths::data_dir().ok())
}

// ---------------------------------------------------------------------------
// Codex

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Detail {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DoctorCheck {
    pub id: String,
    pub category: String,
    /// As Codex writes it: `ok`, `warning`, `fail` (others shown as they come).
    pub status: String,
    pub summary: String,
    pub remediation: Option<String>,
    pub details: Vec<Detail>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CodexDoctor {
    /// `ok`, `warning` or `fail`, from the report.
    pub overall: String,
    pub version: Option<String>,
    pub checks: Vec<DoctorCheck>,
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(text_of).collect::<Vec<_>>().join(", "),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn field(value: &Value, key: &str) -> Option<String> {
    value.get(key).map(text_of).filter(|s| !s.trim().is_empty())
}

/// Reads `codex doctor --json`. Checks come worst first (fail, warning,
/// anything else, ok), then by id. Every text goes through
/// [`secrets::redact`], although Codex already redacts its report.
pub fn parse_codex_doctor(json: &str) -> Option<CodexDoctor> {
    let root: Value = serde_json::from_str(json.trim()).ok()?;
    let checks = root.get("checks")?.as_object()?;
    let clean = |s: String| secrets::redact(&s);
    let mut list: Vec<DoctorCheck> = checks
        .iter()
        .map(|(key, check)| DoctorCheck {
            id: field(check, "id").unwrap_or_else(|| key.clone()),
            category: field(check, "category").unwrap_or_default(),
            status: field(check, "status").unwrap_or_else(|| "unknown".into()),
            summary: clean(field(check, "summary").unwrap_or_default()),
            remediation: field(check, "remediation").map(clean),
            details: check
                .get("details")
                .and_then(Value::as_object)
                .map(|details| {
                    details
                        .iter()
                        .map(|(name, value)| Detail {
                            name: name.clone(),
                            value: clean(text_of(value)),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect();
    let rank = |status: &str| match status {
        "fail" => 0,
        "warning" => 1,
        "ok" => 3,
        _ => 2,
    };
    list.sort_by(|a, b| {
        rank(&a.status)
            .cmp(&rank(&b.status))
            .then_with(|| a.id.cmp(&b.id))
    });
    Some(CodexDoctor {
        overall: field(&root, "overallStatus").unwrap_or_else(|| "unknown".into()),
        version: field(&root, "codexVersion"),
        checks: list,
    })
}

fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}

pub fn run_codex_doctor(program: &Path, env: &[(String, String)]) -> Result<CodexDoctor> {
    let mut call = Invocation::new(program)
        .args(["doctor", "--json"])
        .timeout(CODEX_TIMEOUT);
    if let Some(dir) = neutral_dir() {
        call = call.cwd(dir);
    }
    for (key, value) in env {
        call = call.env(key, value);
    }
    let out = process::run(&call)?;
    parse_codex_doctor(&out.stdout).ok_or_else(|| {
        let detail = first_line(&out.stderr);
        let detail = if detail.is_empty() {
            first_line(&out.stdout)
        } else {
            detail
        };
        CoreError::rule("diag.unreadable", secrets::redact(&detail))
    })
}

// ---------------------------------------------------------------------------
// Claude Code

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaudeDoctor {
    pub text: String,
    /// From its "N warnings found" line; `None` when it printed none.
    pub warnings: Option<u32>,
}

/// Removes terminal colour and cursor codes (`ESC [ … letter`, `ESC ] … BEL`).
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            if c != '\r' {
                out.push(c);
            }
            continue;
        }
        match chars.peek() {
            Some('[') => {
                chars.next();
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() || c == '~' {
                        break;
                    }
                }
            }
            Some(']') => {
                chars.next();
                while let Some(c) = chars.next() {
                    if c == '\u{7}' {
                        break;
                    }
                    if c == '\u{1b}' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {
                chars.next();
            }
        }
    }
    out
}

/// The count in a line such as "5 warnings found" or "1 warning found".
pub fn warning_count(text: &str) -> Option<u32> {
    text.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        let count = words.next()?.parse().ok()?;
        let noun = words.next()?;
        let verb = words.next()?;
        (matches!(noun, "warning" | "warnings") && verb == "found" && words.next().is_none())
            .then_some(count)
    })
}

pub fn parse_claude_doctor(output: &str) -> ClaudeDoctor {
    let text = secrets::redact(strip_ansi(output).trim_end());
    ClaudeDoctor {
        warnings: warning_count(&text),
        text,
    }
}

pub fn run_claude_doctor(program: &Path, env: &[(String, String)]) -> Result<ClaudeDoctor> {
    let mut call = Invocation::new(program)
        .arg("doctor")
        .env("NO_COLOR", "1")
        .timeout(CLAUDE_TIMEOUT);
    if let Some(dir) = neutral_dir() {
        call = call.cwd(dir);
    }
    for (key, value) in env {
        call = call.env(key, value);
    }
    let out = process::run(&call)?;
    let combined = if out.stderr.trim().is_empty() {
        out.stdout
    } else {
        format!("{}\n{}", out.stdout.trim_end(), out.stderr)
    };
    if combined.trim().is_empty() {
        return Err(CoreError::rule(
            "diag.unreadable",
            format!("exit {:?}", out.code),
        ));
    }
    Ok(parse_claude_doctor(&combined))
}

// ---------------------------------------------------------------------------
// The shareable report

/// An error the interface saw this session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ErrorEntry {
    /// ISO 8601, from the interface.
    pub at: String,
    pub code: String,
    pub detail: String,
}

/// What the interface adds to the report: the doctors already run and the
/// errors it saw. The system and the tools are read again here.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportInput {
    pub app_version: String,
    pub language: String,
    pub codex: Option<CodexDoctor>,
    pub claude: Option<ClaudeDoctor>,
    #[serde(default)]
    pub errors: Vec<ErrorEntry>,
}

/// Keeps the last errors only; the interface sends at most this many.
pub const REPORT_ERRORS: usize = 50;

fn probe_line(probe: &Probe) -> String {
    let tool = serde_json::to_value(probe.tool)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    let path = probe
        .path
        .as_ref()
        .map(|p| format!("`{}`", p.display()))
        .unwrap_or_else(|| "—".into());
    let state = match &probe.state {
        ProbeState::Missing => "not found".to_string(),
        ProbeState::Found { version } => version.clone(),
        ProbeState::Unreadable { detail } => format!("unreadable: {detail}"),
    };
    format!("| {tool} | {} | {path} |", state.replace('|', "/"))
}

/// The report as Markdown, before [`sanitize`].
pub fn render_report(
    system: &SystemInfo,
    tools: &[Probe],
    input: &ReportInput,
    generated_at: &str,
) -> String {
    let mut out = String::new();
    let mut line = |text: &str| {
        out.push_str(text);
        out.push('\n');
    };
    line("# AI Assistant Workspace diagnostics");
    line("");
    line(&format!("- Generated: {generated_at}"));
    line(&format!("- App version: {}", input.app_version));
    line(&format!(
        "- System: {} ({}, {})",
        system.os_version.as_deref().unwrap_or("unknown version"),
        system.os,
        system.arch
    ));
    line(&format!("- Interface language: {}", input.language));
    line("");
    line("## Tools");
    line("");
    line("| Tool | Version | Path |");
    line("|---|---|---|");
    for probe in tools {
        line(&probe_line(probe));
    }
    line("");
    line("## Codex: `codex doctor --json`");
    line("");
    match &input.codex {
        None => line("Not run."),
        Some(doctor) => {
            line(&format!(
                "Overall: **{}**{}",
                doctor.overall,
                doctor
                    .version
                    .as_ref()
                    .map(|v| format!(" (Codex {v})"))
                    .unwrap_or_default()
            ));
            line("");
            for check in &doctor.checks {
                line(&format!(
                    "- [{}] `{}` {}",
                    check.status, check.id, check.summary
                ));
                if let Some(fix) = &check.remediation {
                    line(&format!("  - Fix: {fix}"));
                }
                if check.status != "ok" {
                    for detail in &check.details {
                        line(&format!("  - {}: {}", detail.name, detail.value));
                    }
                }
            }
        }
    }
    line("");
    line("## Claude Code: `claude doctor`");
    line("");
    match &input.claude {
        None => line("Not run."),
        Some(doctor) => {
            line("```text");
            line(&doctor.text.replace("```", "'''"));
            line("```");
        }
    }
    line("");
    line("## Errors seen in the app this session");
    line("");
    let errors = &input.errors[input.errors.len().saturating_sub(REPORT_ERRORS)..];
    if errors.is_empty() {
        line("None.");
    }
    for error in errors {
        line(&format!(
            "- {} `{}` {}",
            error.at,
            error.code,
            error.detail.replace('\n', " ")
        ));
    }
    line("");
    line("No project files, credentials or account names are included.");
    out
}

fn is_email_local(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-')
}

fn is_email_domain(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')
}

/// `text` with every e-mail address replaced by `[email]`.
pub fn mask_emails(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'@' {
            i += 1;
            continue;
        }
        let start = (0..i)
            .rev()
            .take_while(|&j| is_email_local(bytes[j]))
            .last()
            .unwrap_or(i);
        let end = i
            + 1
            + bytes[i + 1..]
                .iter()
                .take_while(|b| is_email_domain(**b))
                .count();
        let domain = text[i + 1..end].trim_end_matches(['.', '-']);
        let end = i + 1 + domain.len();
        let tld_ok = domain.rsplit_once('.').is_some_and(|(name, tld)| {
            !name.is_empty() && tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic())
        });
        if start < i && start >= last && tld_ok {
            out.push_str(&text[last..start]);
            out.push_str("[email]");
            last = end;
            i = end;
        } else {
            i += 1;
        }
    }
    out.push_str(&text[last..]);
    out
}

/// The last pass over anything that leaves the app: credentials (the seven
/// patterns of [`secrets`]), e-mail addresses, and the home folder, which
/// usually carries the person's name, written as `~`.
pub fn sanitize(text: &str, home: Option<&Path>) -> String {
    let mut text = secrets::redact(text);
    if let Some(home) = home {
        let home = home.display().to_string();
        let home = home.trim_end_matches(['/', '\\']);
        // A bare "/" or "C:" would turn every path into "~".
        if home.len() > 3 {
            text = text.replace(home, "~");
        }
    }
    mask_emails(&text)
}

/// The report ready to copy or save.
pub fn report(input: &ReportInput, tools: &[Probe], generated_at: &str) -> String {
    let system = system_info();
    let raw = render_report(&system, tools, input, generated_at);
    sanitize(&raw, dirs::home_dir().as_deref())
}

/// Writes the report where the person chose. Only `.md` and `.txt`.
pub fn save_report(path: &Path, text: &str) -> Result<()> {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    if !matches!(extension.as_deref(), Some("md" | "txt")) {
        return Err(CoreError::rule(
            "diag.bad_extension",
            path.display().to_string(),
        ));
    }
    crate::fsx::write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_pretty_name() {
        let text = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 24.04.3 LTS\"\nID=ubuntu\n";
        assert_eq!(pretty_name(text).as_deref(), Some("Ubuntu 24.04.3 LTS"));
        assert_eq!(pretty_name("PRETTY_NAME=Arch\n").as_deref(), Some("Arch"));
        assert_eq!(pretty_name("NAME=x\n"), None);
    }

    #[test]
    fn ansi_codes_are_removed() {
        let text = "\u{1b}[1mClaude Code doctor\u{1b}[0m\r\n\u{1b}]8;;https://x\u{7}link\u{1b}]8;;\u{7} ok";
        assert_eq!(strip_ansi(text), "Claude Code doctor\nlink ok");
    }

    #[test]
    fn warning_line() {
        assert_eq!(warning_count("x\n5 warnings found\n- a"), Some(5));
        assert_eq!(warning_count("1 warning found"), Some(1));
        assert_eq!(warning_count("no warnings found"), None);
        assert_eq!(warning_count("5 warnings found here"), None);
    }

    #[test]
    fn emails_are_masked_and_other_at_signs_kept() {
        assert_eq!(
            mask_emails("Logged in as ana.silva+dev@empresa.com.br."),
            "Logged in as [email]."
        );
        assert_eq!(mask_emails("a@b c@d.e x@host.io"), "a@b c@d.e [email]");
        assert_eq!(
            mask_emails("npm i @openai/codex@latest; @scope/pkg"),
            "npm i @openai/codex@latest; @scope/pkg"
        );
        assert_eq!(mask_emails("user@example.com"), "[email]");
        assert_eq!(mask_emails("@"), "@");
    }

    #[test]
    fn sanitize_hides_home_tokens_and_emails() {
        let home = Path::new("/Users/anglerson");
        let text = "Path: /Users/anglerson/.local/bin/claude\nkey sk-ant-abcdefghijklmnopqrstuvwxyz0123\nby a@b.co";
        assert_eq!(
            sanitize(text, Some(home)),
            "Path: ~/.local/bin/claude\nkey [***]\nby [email]"
        );
        // A root "home" must not turn every path into "~".
        assert_eq!(
            sanitize("/usr/bin/git", Some(Path::new("/"))),
            "/usr/bin/git"
        );
    }
}
