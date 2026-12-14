//! Helpers shared by the integration tests.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// A temporary folder holding fake tools.
pub struct FakeBin {
    pub dir: tempfile::TempDir,
}

impl FakeBin {
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("tempdir"),
        }
    }

    /// Installs a fake tool called `name` that answers according to `spec`.
    pub fn install(&self, name: &str, spec: Value) -> PathBuf {
        let target = self
            .dir
            .path()
            .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        fs::copy(env!("CARGO_BIN_EXE_aiw-fake-tool"), &target).expect("copy fake tool");
        fs::write(
            self.dir.path().join(format!("{name}.spec.json")),
            spec.to_string(),
        )
        .expect("spec");
        target
    }

    /// Every call the tool received, oldest first.
    pub fn calls(&self, name: &str) -> Vec<Value> {
        let path = self.dir.path().join(format!("{name}.calls.jsonl"));
        fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).expect("call line"))
            .collect()
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }
}
