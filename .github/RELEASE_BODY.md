AI Assistant Workspace is a local-first desktop workspace for **OpenAI Codex CLI and Claude Code**. Run both coding agents side by side, keep separate configuration folders for company and personal accounts, and work across projects with an integrated terminal, Git worktrees and checkpoints.

## TokenEconomizer status fix

Overview now reads the installed plugin from each agent for the default account, including manual installs. It shows the plugin version, source folder and Python prerequisite. **Check again** refreshes these readings, and the card opens **Integrations** for account-specific setup. Failed checks show an unknown status.

## Install, update and diagnose your tools

- **Instructions** brings Codex CLI, Claude Code, RTK and Microsoft TokenEconomizer into one setup guide. It includes copyable commands, prerequisites and links to the official guides.
- **Integrations** is where you install and update RTK and TokenEconomizer for the selected account. TokenEconomizer requires Git, Python 3.10 or newer and an installed agent. The panel explains missing prerequisites before installation and now detects Python through the Windows launcher.
- **Diagnostics** checks CLI health and versions. Existing CLIs can run their update commands after confirmation. Install Codex and Claude Code by running the official commands in your own terminal.

## What's included

- **Projects and Git:** open or create project folders, inspect diffs and branches, keep progress checkpoints, and create isolated worktrees for parallel agent tasks.
- **Codex CLI and Claude Code:** launch the official CLIs with separate accounts, selectable working folders, terminal tabs and split or grid layouts.
- **CLI installation and updates:** Diagnostics provides copyable official install commands for macOS, Linux and Windows, vendor guides, version checks and the agents' own update commands. Claude Code's native installer updates in the background.
- **Token integrations:** inspect RTK and Microsoft TokenEconomizer, preview account-specific changes and review tool-reported usage metrics.
- **Prompt library:** use ready-made or saved prompts in a session or add one to a project for both agents.
- **Local-first settings:** choose English or one of nine additional interface languages, light/dark/black themes and a blue accent. Project files and credentials are not uploaded by the workspace.
- **MIT licensed:** source code is available in this repository.

## Download

| Platform | Download from Assets |
| --- | --- |
| macOS · Apple silicon | `.dmg` |
| Windows · x64 | `.exe` or `.msi` |
| Linux · x64 | `.deb`, `.rpm` or `.AppImage` |

The Assets section also contains the source archive, English screenshots and SHA-256 checksums. Setup and prerequisites are covered in the [installation guide](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/blob/main/docs/GETTING_STARTED.md).

Codex CLI and Claude Code are separate vendor tools; install and sign in to them before starting an agent session. The app does not include provider subscriptions, API keys or model credits. The app's own update check is informational; to update the desktop app, download and install the newer release. The macOS package is ad-hoc signed and not notarized.

<details>
<summary>English screenshots</summary>

### Instructions

![Instructions page in English](https://raw.githubusercontent.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/main/docs/images/instructions-en.jpg)

![RTK and TokenEconomizer setup in English](https://raw.githubusercontent.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/main/docs/images/integration-instructions-en.jpg)

### CLI installation dialogs

![Codex CLI installation dialog in English](https://raw.githubusercontent.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/main/docs/images/install-codex-en.jpg)

![Claude Code installation dialog in English](https://raw.githubusercontent.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/main/docs/images/install-claude-en.jpg)

### Overview

![Overview in English](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/blob/main/docs/images/overview-en.png?raw=1)

### Projects

![Projects in English](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/blob/main/docs/images/projects-en.png?raw=1)

### Terminal

![Terminal in English](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/blob/main/docs/images/terminal-en.png?raw=1)

</details>

For the full feature guide, screenshots and validation notes, see the [README](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude#readme) and [changelog](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/blob/main/CHANGELOG.md).
