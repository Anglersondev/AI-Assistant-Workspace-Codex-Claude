# Changelog

## 1.1.0 — 2026-12-17

Stability and performance release. Fixes the causes of start-up hangs, frozen terminals and lost changes found in a full review of 1.0.0, removes repeated work from the terminal and the session form, and lets you drag files into a session.

### Added

- Drag files or folders from Finder, Explorer or a file manager onto a session to type their paths, as Terminal on macOS does: each path is escaped (quoted on Windows), several files are separated by spaces, and the session under the pointer is highlighted while you drag. Claude Code reads a dropped image as an attachment.

### Fixed

- The app no longer waits indefinitely at start-up, or in any check, when a program it ran left a background process holding its output open (for example a shell start-up file that starts a daemon). The time limit of each call now also covers reading the output.
- Typing into a session whose program has stopped reading can no longer freeze the window or the other sessions. Input goes to a writer thread per session instead of being written while holding the lock shared by every session.
- Favorites, own prompts, projects and accounts changed at the same moment are all saved. Each change now reads and writes its file under one lock.
- A session that finished starting while another was opened or closed is no longer dropped from, or put back into, the list of tabs.
- A tab whose program ended while another tab was shown stops showing it as running.

### Faster

- Terminal output that arrives while the interface is busy is delivered in one message instead of one message per small read, which matters most on macOS, where a pseudo-terminal hands over about 1 KiB at a time.
- The command preview no longer starts the agent (`--version`) for every key typed in the first message: the version is remembered while the program file is unchanged, for up to 30 seconds, and the preview waits for a pause in typing.
- Resizing the window measures each terminal once per frame and tells the program only when the number of columns or rows changed.
- The kept output of a busy session is trimmed in steps instead of being copied on every piece of output.

## 1.0.0 · TokenEconomizer overview correction

- Overview reads the actual TokenEconomizer plugin state from Codex CLI and Claude Code for the default account, including manual installations outside the app's clone.
- Check again refreshes the integration state. The card reports each agent's version, plugin status, source folder and Python requirement, and links directly to Integrations.
- A failed plugin check is shown as unknown instead of treating it as an absent installation.

## 1.0.0 · Setup guide refresh

- Added an Instructions page for Codex CLI, Claude Code, RTK and Microsoft TokenEconomizer. Includes copyable commands, prerequisites and links to installation, update and diagnosis controls.
- TokenEconomizer shows its missing prerequisites before installation and recognizes the Windows Python launcher.

## 1.0.0 · Build 1 — CLI setup refresh

- Diagnostics shows copyable installation and update commands for Codex CLI and Claude Code, with links to the official setup guides. When a tool is missing, its installation instructions are available before running the online version check.
- The desktop app is updated by downloading the latest installer. Native Claude Code installations can update in the background.

## 1.0.0 · Build 2 — 2026-12-15

Project management, worktrees, the prompt library, diagnostics, a full Settings page and the import from version 1 join the terminal, account, RTK and TokenEconomizer work of 1.0.0.

### Added

- Projects: open, create and organize projects, with agent instructions, context size, progress checkpoints and hand-off to the other agent for review.
- Git status, diff, branches and commits (read-only), and one worktree per agent and task with compare and safe removal.
- Prompt library: ready-made and your own prompts, favorites and categories; start a session with one, or add it to a project as a skill for both agents.
- ZIP backup and restore. The preview now also points out files whose content looks like a password, key or token, with the line, and leaves them out by default.
- Diagnostics page: system and tool versions, the official `codex doctor --json` and `claude doctor` checks, update checks against the official release tags (only when asked), updating Codex CLI and Claude Code through their own `update` command, and a shareable report with credentials, e-mail addresses and the home folder removed.
- Settings page: appearance, terminal, keyboard shortcuts, privacy and data (with "Reset interface preferences") and About.
- Command palette: ⌘K on macOS, Ctrl+Shift+P on Windows and Linux.
- Import from version 1 (Assistente IA): recent and favorite projects, the folder for new projects, the language and each project's agent, model, effort and mode, after a preview. Passwords, tokens and sign-ins are never read.
- New projects open in the folder used last time.

### Changed

- The default accent uses an Apple-inspired blue in light, dark and black themes. The app icon and social preview use the same blue palette. Accent text passes the 4.5:1 contrast checks.
- Tab stays inside open dialogs, and the language selector has an accessible name.
- Diagnostics gives the tool paths the free width, so they are no longer cut off at the default window size.
- English text uses US spelling throughout ("color").

### Fixed

- Create Windows worktrees using the path format returned by Git.

### Known limitations

- macOS builds still use an ad-hoc signature (no Developer ID or notarization).
- The Mac build was opened and tested with a sample project. Reading version 1's macOS preferences and testing per-account Keychain sign-ins still need a manual check.
- Updating Codex CLI or Claude Code runs their own `update` command; the result depends on that command and on network access to the vendor's servers.

## 1.0.0 — 2026-12-14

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
- Version metadata aligned to `1.0.0` and repeatable release build workflow.

### Fixed

- Use an explicit ad-hoc signature for the macOS application bundle.
- Keep Unix RTK output fixtures on Unix and test native absolute paths on every platform.
- Gate the Unix-only file synchronization import so strict Windows lint can run.

### Known limitations

Project management, worktrees, the prompt library, expanded diagnostics and migration remain unfinished. This is a pre-release; macOS distribution is not Developer ID signed or notarized. See [the roadmap](docs/ROADMAP.md).
