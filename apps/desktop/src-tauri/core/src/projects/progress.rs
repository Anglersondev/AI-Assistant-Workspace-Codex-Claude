//! The progress file, the bridge between the two agents (D-18): reading it,
//! adding a checkpoint in version 1's format and moving old checkpoints to
//! the legacy folder.
//!
//! A checkpoint is `## Checkpoint · <date> · <from> → <to>` followed by
//! `###` sections, appended at the end of the file (`desktop/workflows.py`).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::error::{CoreError, Result};
use crate::fsx;
use crate::timefmt;

use super::templates;
use super::{Lang, layout, safe};

/// Checkpoints kept in the file when compacting (version 1).
pub const KEEP: usize = 3;
const HEADING: &str = "## Checkpoint · ";
const MAX_NOTE: usize = 60_000;
const MAX_READ: u64 = 2 * 1024 * 1024;

pub fn checkpoint_count(text: &str) -> usize {
    text.lines().filter(|l| l.starts_with(HEADING)).count()
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckpointSummary {
    pub date: String,
    pub from: String,
    pub to: String,
    pub next: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProgressView {
    pub language: Lang,
    pub path: String,
    pub exists: bool,
    pub text: String,
    pub bytes: u64,
    pub checkpoints: Vec<CheckpointSummary>,
}

fn parse_checkpoints(text: &str, next_label: &str) -> Vec<CheckpointSummary> {
    let mut out: Vec<CheckpointSummary> = Vec::new();
    let mut in_next = false;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(HEADING) {
            in_next = false;
            let mut parts = rest.splitn(2, " · ");
            let date = parts.next().unwrap_or("").trim().to_string();
            let route = parts.next().unwrap_or("");
            let (from, to) = route.split_once('→').unwrap_or((route, ""));
            out.push(CheckpointSummary {
                date,
                from: from.trim().to_string(),
                to: to.trim().to_string(),
                next: None,
            });
            continue;
        }
        if line.starts_with("## ") {
            in_next = false;
            continue;
        }
        if let Some(title) = line.strip_prefix("### ") {
            in_next = title.trim() == next_label;
            continue;
        }
        if in_next
            && !line.trim().is_empty()
            && let Some(last) = out.last_mut()
        {
            let next = last.next.get_or_insert_with(String::new);
            if !next.is_empty() {
                next.push('\n');
            }
            next.push_str(line.trim_end());
        }
    }
    out
}

pub fn read(project: &Path, fallback: Lang) -> Result<ProgressView> {
    let lang = layout::detect(project, fallback);
    let path = lang.layout().progress;
    let bytes = safe::read_limited(project, path, MAX_READ)?;
    let labels = &templates::for_lang(lang).checkpoint;
    let text = bytes
        .as_deref()
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();
    Ok(ProgressView {
        language: lang,
        path: path.to_string(),
        exists: bytes.is_some(),
        bytes: bytes.as_ref().map(|b| b.len() as u64).unwrap_or(0),
        checkpoints: parse_checkpoints(&text, &labels.next),
        text,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Checkpoint {
    pub from: Agent,
    pub to: Agent,
    /// Local date and time with offset, as the interface shows it,
    /// e.g. `2026-12-14T18:55-03:00`.
    pub date: String,
    #[serde(default)]
    pub files: String,
    #[serde(default)]
    pub tests: String,
    #[serde(default)]
    pub decisions: String,
    #[serde(default)]
    pub issues: String,
    pub next: String,
}

/// `YYYY-MM-DDTHH:MM` followed by `Z` or `±HH:MM`.
fn valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    if b.len() < 17 {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| b[range].iter().all(u8::is_ascii_digit);
    let head = digits(0..4)
        && b[4] == b'-'
        && digits(5..7)
        && b[7] == b'-'
        && digits(8..10)
        && b[10] == b'T'
        && digits(11..13)
        && b[13] == b':'
        && digits(14..16);
    let tail = &date[16..];
    head && (tail == "Z"
        || (tail.len() == 6
            && (tail.starts_with('+') || tail.starts_with('-'))
            && tail.as_bytes()[3] == b':'
            && tail[1..3].bytes().all(|c| c.is_ascii_digit())
            && tail[4..6].bytes().all(|c| c.is_ascii_digit())))
}

fn agent_name(agent: Agent) -> &'static str {
    agent.program_name()
}

pub fn note(checkpoint: &Checkpoint, lang: Lang) -> String {
    let labels = &templates::for_lang(lang).checkpoint;
    let mut sections: Vec<(&str, String)> = vec![
        (&labels.files, checkpoint.files.trim().to_string()),
        (&labels.tests, checkpoint.tests.trim().to_string()),
    ];
    if sections[0].1.is_empty() {
        sections[0].1 = "—".into();
    }
    if sections[1].1.is_empty() {
        sections[1].1 = labels.no_tests.clone();
    }
    for (title, value) in [
        (&labels.decisions, &checkpoint.decisions),
        (&labels.open_issues, &checkpoint.issues),
    ] {
        if !value.trim().is_empty() {
            sections.push((title, value.trim().to_string()));
        }
    }
    sections.push((&labels.next, checkpoint.next.trim().to_string()));
    let body: String = sections
        .iter()
        .map(|(title, value)| format!("\n### {title}\n{value}\n"))
        .collect();
    format!(
        "\n\n{HEADING}{} · {} → {}\n{body}",
        checkpoint.date,
        agent_name(checkpoint.from),
        agent_name(checkpoint.to)
    )
}

/// Appends a checkpoint, creating the progress file from the template when
/// it does not exist yet. Returns the progress file's path.
pub fn append(project: &Path, fallback: Lang, checkpoint: &Checkpoint) -> Result<String> {
    if checkpoint.next.trim().is_empty() {
        return Err(CoreError::rule("progress.next_required", ""));
    }
    if !valid_date(&checkpoint.date) {
        return Err(CoreError::rule(
            "progress.bad_date",
            checkpoint.date.clone(),
        ));
    }
    let lang = layout::detect(project, fallback);
    let relative = lang.layout().progress;
    let text = note(checkpoint, lang);
    if text.len() > MAX_NOTE {
        return Err(CoreError::rule("progress.too_large", relative));
    }
    let path = safe::join(project, relative)?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if !meta.is_file() => return Err(CoreError::NotAFile(relative.into())),
        Ok(_) => {}
        Err(_) => {
            let name = project
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let template = templates::fill(
                &templates::for_lang(lang).progress_md,
                &super::create::template_values(lang.layout(), &name),
            );
            safe::write_new(project, relative, template.trim_end().as_bytes())?;
        }
    }
    let mut file = OpenOptions::new().append(true).open(&path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(relative.to_string())
}

/// Moves all but the last three checkpoints into a new file in the legacy
/// folder, keeping every other line of the progress file byte for byte and
/// leaving a note where they were. Returns the new file, or `None` when there
/// were three or fewer.
pub fn compact(project: &Path, fallback: Lang) -> Result<Option<String>> {
    let lang = layout::detect(project, fallback);
    let layout = lang.layout();
    let Some(bytes) = safe::read_limited(project, layout.progress, MAX_READ)? else {
        return Err(CoreError::rule("progress.missing", layout.progress));
    };
    let text = String::from_utf8(bytes)
        .map_err(|_| CoreError::rule("progress.not_utf8", layout.progress))?;
    let total = checkpoint_count(&text);
    if total <= KEEP {
        return Ok(None);
    }
    let stem = Path::new(layout.progress)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "progress".into());
    let name = format!(
        "{stem}-checkpoints-{}.md",
        timefmt::stamp(timefmt::now_secs())
    );
    let relative = format!("{}/{name}", layout.legacy);
    let label = &templates::for_lang(lang).checkpoint.earlier;

    let mut kept = String::new();
    let mut moved = String::new();
    let (mut seen, mut inside, mut old, mut noted) = (0, false, false, false);
    for line in text.split_inclusive('\n') {
        if line.starts_with("## ") {
            inside = line.starts_with(HEADING);
            if inside {
                seen += 1;
            }
            old = inside && seen <= total - KEEP;
            if inside && seen == total - KEEP + 1 && !noted {
                kept.push_str(&format!("_{label}: {relative}_\n\n"));
                noted = true;
            }
        }
        if inside && old {
            moved.push_str(line);
        } else {
            kept.push_str(line);
        }
    }
    let archive = safe::write_new(project, &relative, moved.as_bytes())?;
    let target = safe::join(project, layout.progress)?;
    if let Err(error) = fsx::write_atomic(&target, kept.as_bytes()) {
        // The progress file is untouched; the new copy is not needed.
        let _ = fs::remove_file(archive);
        return Err(error);
    }
    Ok(Some(relative))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_need_an_offset() {
        assert!(valid_date("2026-12-14T18:55-03:00"));
        assert!(valid_date("2026-12-14T21:55Z"));
        assert!(!valid_date("2026-12-14 18:55"));
        assert!(!valid_date("2026-12-14T18:55-0300"));
        assert!(!valid_date("2026-12-14T18:55-03:00\n## x"));
    }
}
