# Changelog

## 0.1.0-beta.1 — 2026-12-14

First public beta packaging of AI Assistant Workspace, based on the supplied phase-6 source snapshot.

### Included

- Desktop workspace for OpenAI Codex CLI and Claude Code, built with Tauri, Rust, React and TypeScript.
- Parallel terminal tabs, split/grid views, focus mode, session filters and terminal appearance controls.
- Account-specific configuration folders and official agent authentication flows.
- RTK setup controls, per-account hook previews, backups, status checks and reported token savings.
- Microsoft TokenEconomizer plugin management, diagnostics, project/global profiles and token usage ledger.
- Ten interface languages, English by default, with light, dark and black themes.

### Release presentation

- English README, setup guide, roadmap, contribution and security documentation.
- English desktop screenshots and a 1280 × 640 social preview using the existing app identity.
- Version metadata aligned to `0.1.0-beta.1` and repeatable release build workflow.

### Fixed

- Use an explicit ad-hoc signature for the macOS application bundle.
- Keep Unix RTK output fixtures on Unix and test native absolute paths on every platform.
- Map the beta version to the numeric MSI version required by Windows Installer.
- Gate the Unix-only file synchronization import so strict Windows lint can run.

### Known limitations

Project management, worktrees, the prompt library, expanded diagnostics and migration remain unfinished. This is a pre-release; macOS distribution is not Developer ID signed or notarized. See [the roadmap](docs/ROADMAP.md).
