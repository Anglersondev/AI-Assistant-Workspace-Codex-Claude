# Roadmap and beta limitations

This release packages the phase-6 source snapshot. The original engineering documents are preserved in `docs/`; their test evidence describes the recorded environment, not a guarantee that every platform has been verified.

| Area | Beta scope |
| --- | --- |
| Agent sessions | Codex CLI and Claude Code launch controls, continuation/history, integrated PTYs and system-terminal support |
| Parallel work | Terminal tabs, split/grid layouts, session filters and focus mode |
| Accounts | Per-agent configuration folders, official sign-in flows and shared-environment notices |
| RTK | Detection, setup/update/removal, hook previews, backups, verification and reported savings |
| TokenEconomizer | Official plugin setup per agent/account, diagnostics, profiles, catalog and token ledger |
| Appearance | Ten languages, light/dark/black themes, accents and terminal customization |
| Project management | Planned; navigation currently opens a placeholder |
| Git worktrees and review handoff | Planned; no worktree management in this beta |
| Prompt library and checkpoints | Planned |
| Expanded diagnostics and migration | Planned |
| Store distribution and automatic updates | Not included in this beta |

## Validation still needed

- Full company sign-in and macOS Keychain isolation checks across account folders.
- First-session TokenEconomizer hook approval in real Codex/Claude sessions on macOS.
- TokenEconomizer updates when upstream has a newer commit, and proposal apply/restore against populated real projects.
- Platform-specific manual checks beyond the current capture/build environment.
- Native review of translations and broader accessibility validation.

For the complete evidence trail, see [the original feature matrix](matriz-funcionalidades.md) and [phase-6 integration notes](evidencias/fase-6.md). Planned features have no promised delivery date.
