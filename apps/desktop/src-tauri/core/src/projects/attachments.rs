//! Copies files into the project's attachments folder. An existing file is
//! never replaced: a copy with the same name gets ` (2)`, ` (3)`… before the
//! extension.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{CoreError, Result};

use super::{Lang, layout, safe};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Attached {
    pub source: PathBuf,
    /// Path inside the project, with `/`.
    pub path: String,
    pub bytes: u64,
}

fn candidate(name: &str, n: usize) -> String {
    if n == 1 {
        return name.to_string();
    }
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{stem} ({n}).{ext}"),
        _ => format!("{name} ({n})"),
    }
}

pub fn attach(project: &Path, fallback: Lang, sources: &[PathBuf]) -> Result<Vec<Attached>> {
    let folder = layout::detect(project, fallback).layout().attachments;
    let mut done = Vec::new();
    for source in sources {
        let meta = fs::symlink_metadata(source)?;
        if !meta.is_file() {
            return Err(CoreError::NotAFile(source.display().to_string()));
        }
        if source.starts_with(project) {
            return Err(CoreError::rule(
                "attach.inside_project",
                source.display().to_string(),
            ));
        }
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| CoreError::NotAFile(source.display().to_string()))?;
        safe::create_dirs(project, folder)?;
        let mut n = 1;
        let (relative, mut target) = loop {
            let relative = format!("{folder}/{}", candidate(&name, n));
            let path = safe::join(project, &relative)?;
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => break (relative, file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && n < 1000 => n += 1,
                Err(e) => return Err(e.into()),
            }
        };
        let bytes = io::copy(&mut File::open(source)?, &mut target)?;
        target.sync_all()?;
        done.push(Attached {
            source: source.clone(),
            path: relative,
            bytes,
        });
    }
    Ok(done)
}
