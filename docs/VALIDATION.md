# Validation

## TokenEconomizer Overview correction · 2026-12-15

- Frontend production build and all 185 interface tests passed. The regression checks cover manual plugin installation, a missing app-managed clone, plugin-list failures and refreshing the installation state.
- Opened the macOS build and read the default account's real installations from both agents. The card showed TokenEconomizer 0.1.0 installed and enabled for Claude Code and Codex, and reported the detected Python 3.9.6 prerequisite failure separately.
- The card's Integrations button opened the management screen. The updated English Overview capture shows these actual readings.

## CLI install guidance and macOS package · 2026-12-15

- `npm run build` passed after adding operating-system-specific CLI install instructions and clipboard buttons in Diagnostics.
- `cargo fmt --all --check` and `cargo check --workspace --locked` passed with Rust 1.100.1.
- The native macOS app and Apple silicon DMG built from this source. `hdiutil verify` reports a valid checksum; the app is ad-hoc signed and not notarized.
- Opened the built app on macOS, confirmed both missing-CLI rows offer **Install instructions**, and tested the clipboard button in the Claude Code dialog. Both dialogs were captured in English.
- The social preview was regenerated from its SVG at 1280 × 640. The English screenshot archive includes the two installation dialogs alongside the existing views in the blue theme.

The GitHub Actions **Release builds** workflow records builds and package checks for macOS, Windows and Linux. The macOS observations above were made locally.

## 1.0.0 · Build 2 · macOS Apple silicon

The frontend production build and 183 frontend tests passed on macOS, including the contrast checks for the blue accent. The Rust workspace tests, formatting and Clippy passed. The blue app opened on macOS, where Projects opened a sample Git repository and Command–K opened the palette. The README and release screenshots were captured in that app with the interface set to English. The release DMG passed `hdiutil verify`, and the app inside it uses an ad-hoc signature.

## 1.0.0 · Build 2 · Linux x86_64, 2026-12-15

Local checks on Ubuntu 24.04.5 LTS with Node.js 22.23.5 and Rust 1.97.0, from the committed lockfiles:

- TypeScript check and frontend production build passed (main bundle 371 kB, 115 kB gzip; each new page loads as its own file).
- 183 interface tests passed (32 files), including the new check that the version is the same in all seven places and has a CHANGELOG entry.
- 185 Rust tests passed across the app and core workspace.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and the CI guard against shell-string execution passed.
- The source ZIP was unpacked in an empty folder and the same checks were run there.

The new screens were exercised in a desktop debug build on a virtual display with a test home folder and data folder. The records include outcomes checked outside the app, such as `git worktree list`, `unzip -l`, process arguments, and file contents. [Projects, Git, worktrees and library](evidencias/fase-7.md) · [Diagnostics, updates and settings](evidencias/fase-8.md) · [Import from version 1](evidencias/fase-9.md)

The Linux run used Codex CLI 0.177.4 and Claude Code 2.1.347 in a signed-out state. Importing real macOS preferences, per-account Keychain sign-ins, and end-to-end runs with authenticated agents are still open validation items. [Roadmap](ROADMAP.md)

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
