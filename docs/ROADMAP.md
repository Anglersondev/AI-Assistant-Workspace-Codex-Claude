# Roadmap and known limitations

The current 1.0.0 installers include Projects, Worktrees, Library, Diagnostics, Settings, and import from Assistente IA. Diagnostics includes official CLI setup commands. The engineering records document which flows were exercised and on which platforms.

| Area | Scope in the current source |
| --- | --- |
| Agent sessions | Codex CLI and Claude Code launch controls, continuation/history, integrated PTYs and system-terminal support |
| Parallel work | Terminal tabs, split/grid layouts, session filters and focus mode |
| Accounts | Per-agent configuration folders, official sign-in flows and shared-environment notices |
| RTK | Detection, setup/update/removal, hook previews, backups, verification and reported savings |
| TokenEconomizer | Official plugin setup per agent/account, diagnostics, profiles, catalog and token ledger |
| Appearance | Ten languages, light/dark/black themes, accents and terminal customization |
| Project management | Open, create and organize projects; instructions, context size, progress checkpoints, Git status and diff, attachments, ZIP backup and restore |
| Git worktrees and review handoff | One worktree per agent and task, compare and safe removal; hand a checkpoint to the other agent for review |
| Prompt library and checkpoints | Prompt library with ready-made and own prompts, usable in a session or as a project skill; checkpoints in the project's progress file (`DOCS/PROGRESS.md` in English) |
| Diagnostics and settings | Official `codex doctor` / `claude doctor` checks, update checks against official release tags, a shareable report with personal data removed, a full Settings page and a command palette |
| Migration from the previous app | Imports recent and favorite projects, the folder for new projects, the language and each project's agent from version 1 (Assistente IA), after a preview; never credentials |
| Store distribution and automatic app updates | Not included. Diagnostics reports versions on request; install guidance links to official CLI installers, while desktop app updates still require a release installer |

## Validation still needed

- Full company sign-in and macOS Keychain isolation checks across account folders.
- First-session TokenEconomizer hook approval in real Codex/Claude sessions on macOS.
- TokenEconomizer updates when upstream has a newer commit, and proposal apply/restore against populated real projects.
- Platform-specific manual checks beyond the current capture/build environment.
- On macOS, reading version 1’s preferences during import and checking the remaining keyboard shortcuts. Command–K was checked in Build 2.
- With signed-in agents: a session reading `AGENTS.md` through `CLAUDE.md`, and project skills listed by both agents.
- Native review of translations and broader accessibility validation.

For the complete evidence trail, see [the original feature matrix](matriz-funcionalidades.md), the [phase-6 integration notes](evidencias/fase-6.md) and the records for [projects and worktrees](evidencias/fase-7.md), [diagnostics and settings](evidencias/fase-8.md) and [the import from version 1](evidencias/fase-9.md). Planned features have no promised delivery date.
