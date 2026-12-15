# Validation

## 1.0.0 · Build 2 · macOS Apple silicon

The frontend production build and 183 frontend tests passed on macOS, including the contrast checks for the blue accent. The Rust workspace tests, formatting and Clippy passed. The blue app opened on macOS, where Projects opened a sample Git repository and Command–K opened the palette. The English screenshots in the README were captured from that Mac build.

## 1.0.0 · Build 2 · Linux x86_64, 2026-12-15

Local checks on Ubuntu 24.04.5 LTS with Node.js 22.23.5 and Rust 1.97.0, from the committed lockfiles:

- TypeScript check and frontend production build passed (main bundle 371 kB, 115 kB gzip; each new page loads as its own file).
- 183 interface tests passed (32 files), including the new check that the version is the same in all seven places and has a CHANGELOG entry.
- 185 Rust tests passed across the app and core workspace.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and the CI guard against shell-string execution passed. Clippy for the Windows target and for the core on macOS passed when the Rust code was last changed (phase 9); nothing in the Rust code changed after that.
- The source ZIP was unpacked in an empty folder and the same checks were run there.

Every new page was used in the real desktop app (debug build on a virtual display), with a test home folder and data folder so no real configuration was touched. The records, with what was checked outside the app (`git worktree list`, `unzip -l`, `/proc/<pid>/cmdline`, file contents), are in [projects, Git, worktrees and library](evidencias/fase-7.md), [diagnostics, updates and settings](evidencias/fase-8.md) and [the import from version 1](evidencias/fase-9.md). The new screenshots in `docs/images/` come from the same kind of session, with a sample project.

Not covered on this machine: a real Mac (the `⌘` shortcuts, reading version 1's macOS preferences, per-account Keychain sign-ins) and signed-in agent sessions. Codex CLI 0.177.4 and Claude Code 2.1.347 were installed but signed out. See [the roadmap](ROADMAP.md).

## 1.0.0 · macOS ARM64, 2026-12-14


- Node.js 26.15.0; Rust 1.100.1. Dependencies installed from the committed lockfiles.
- Frontend production build and TypeScript check passed.
- 103 interface tests passed (17 files).
- 106 Rust tests passed across the app and core workspace.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed.
- Release `.app` and `.dmg` built successfully for Apple silicon; macOS bundle uses an ad-hoc signature (no Developer ID or notarization).
- The packaged app was launched from Finder; Overview, Terminal and Integrations were inspected. English screenshots are in `docs/images/`.

Capture environment: RTK 1.3.0 detected, Codex and Claude CLIs not installed, Python 3.9.6 detected and correctly rejected for TokenEconomizer (requires 3.10+). No agent session, sign-in, hook mutation or plugin installation was performed during this check. Screenshots show those actual states.

This validates compilation, automated behavior and basic native UI loading. It does not complete real-account authentication or multi-agent/plugin end-to-end checks. See [the roadmap](ROADMAP.md). GitHub CI results are published under the repository's Actions tab.
