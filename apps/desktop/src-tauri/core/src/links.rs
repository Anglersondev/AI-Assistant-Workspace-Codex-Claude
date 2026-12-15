//! The app's web links, opened in the default browser. The interface names a
//! link; it never sends a URL, so no other address can be opened through this path.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{CoreError, Result, process};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    /// The author's site.
    Website,
    /// Donation page (Pix), the same one the v1 used.
    Donate,
    /// This app's releases.
    AppReleases,
    /// Codex CLI's releases, with their notes.
    CodexReleases,
    /// Claude Code's change log.
    ClaudeChangelog,
    /// Official Codex CLI installation guide.
    CodexInstall,
    /// Official Claude Code installation guide.
    ClaudeInstall,
    /// RTK installation documentation.
    RtkInstall,
    /// Microsoft TokenEconomizer installation documentation.
    TeInstall,
}

impl Link {
    pub const ALL: [Link; 9] = [
        Link::Website,
        Link::Donate,
        Link::AppReleases,
        Link::CodexReleases,
        Link::ClaudeChangelog,
        Link::CodexInstall,
        Link::ClaudeInstall,
        Link::RtkInstall,
        Link::TeInstall,
    ];

    pub fn url(self) -> &'static str {
        match self {
            Link::Website => "https://anglerson.com.br",
            Link::Donate => "https://pixgg.com/Anglerson",
            Link::AppReleases => {
                "https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases"
            }
            Link::CodexReleases => "https://github.com/openai/codex/releases",
            Link::ClaudeChangelog => {
                "https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md"
            }
            Link::CodexInstall => "https://developers.openai.com/codex/cli",
            Link::ClaudeInstall => "https://code.claude.com/docs/en/setup",
            Link::RtkInstall => "https://github.com/rtk-ai/rtk#install--forget",
            Link::TeInstall => "https://github.com/microsoft/TokenEconomizer#quick-start",
        }
    }
}

/// The system's own way to open an address: `open` on macOS, `xdg-open` on
/// Linux, Explorer on Windows. The address is one argument.
pub fn opener(url: &str) -> Option<(PathBuf, Vec<String>)> {
    let program = if cfg!(target_os = "macos") {
        Some(PathBuf::from("/usr/bin/open")).filter(|p| p.exists())
    } else if cfg!(windows) {
        process::find_program("explorer")
    } else {
        process::find_program("xdg-open")
    }?;
    Some((program, vec![url.to_string()]))
}

/// Opens `link` in the default browser and returns once the opener started.
pub fn open(link: Link) -> Result<()> {
    let (program, args) = opener(link.url()).ok_or_else(|| CoreError::Tool {
        program: "browser".into(),
        detail: "no program to open web addresses".into(),
    })?;
    spawn_detached(&program, &args)
}

/// Shows a folder in Finder, Explorer or the desktop's file manager. Only an
/// existing folder, by its full canonical path, is accepted.
pub fn reveal(folder: &std::path::Path) -> Result<()> {
    let canonical = std::fs::canonicalize(folder)?;
    if !canonical.is_dir() {
        return Err(CoreError::NotAFile(folder.display().to_string()));
    }
    let text = canonical.display().to_string();
    let (program, args) = opener(&text).ok_or_else(|| CoreError::Tool {
        program: "file manager".into(),
        detail: "no program to open folders".into(),
    })?;
    spawn_detached(&program, &args)
}

fn spawn_detached(program: &std::path::Path, args: &[String]) -> Result<()> {
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|source| CoreError::Spawn {
            program: program.display().to_string(),
            source,
        })?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_fixed_https_addresses() {
        assert_eq!(Link::Website.url(), "https://anglerson.com.br");
        assert_eq!(Link::Donate.url(), "https://pixgg.com/Anglerson");
        assert_eq!(
            Link::CodexInstall.url(),
            "https://developers.openai.com/codex/cli"
        );
        assert_eq!(
            Link::ClaudeInstall.url(),
            "https://code.claude.com/docs/en/setup"
        );
        for link in Link::ALL {
            assert!(link.url().starts_with("https://"));
        }
        // The interface can only name one of these; an address is refused.
        assert!(serde_json::from_str::<Link>("\"https://example.com\"").is_err());
        assert_eq!(
            serde_json::from_str::<Link>("\"donate\"").unwrap(),
            Link::Donate
        );
    }

    #[test]
    fn the_address_is_a_single_argument() {
        if let Some((_, args)) = opener("https://anglerson.com.br") {
            assert_eq!(args, ["https://anglerson.com.br"]);
        }
    }
}
