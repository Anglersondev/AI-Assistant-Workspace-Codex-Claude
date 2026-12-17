<div align="center">

<img src="apps/desktop/src-tauri/icons/128x128@2x.png" width="96" alt="AI Assistant Workspace icon" />

# AI Assistant Workspace for Codex CLI & Claude Code

**Run AI coding agents side by side. Keep company accounts organized. Understand your token integrations.**

A local-first desktop workspace for **OpenAI Codex CLI** and **Claude Code**, built with **Tauri, Rust, React and TypeScript**, with integrated terminals, account-specific configuration folders, **RTK** controls and **Microsoft TokenEconomizer** integration.

### [Download AI Assistant Workspace 1.1.0](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/latest)

**[Installers for macOS, Windows and Linux](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/latest)** · [Installation guide](docs/GETTING_STARTED.md) · [Website](https://anglerson.com.br)

![Version 1.1.0](https://img.shields.io/badge/version-1.1.0-0065d0)
![Public preview](https://img.shields.io/badge/status-public%20preview-d99a22)
![MIT license](https://img.shields.io/github/license/Anglersondev/AI-Assistant-Workspace-Codex-Claude)
[![CI](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/actions/workflows/ci.yml/badge.svg)](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/actions/workflows/ci.yml)

</div>

> **1.1.0** is a public preview with Projects, Git and Worktrees, the prompt library, Diagnostics, Settings, and import from Assistente IA. Choose your platform in the release Assets.

![AI Assistant Workspace overview in English](docs/images/overview-en.png)

## What is AI Assistant Workspace?

AI Assistant Workspace is a desktop application that brings the official Codex CLI and Claude Code tools into one working environment. You choose the agent, the account, a folder on your computer, and the session options. The app prepares a command, shows a preview, and starts the installed agent in an interactive terminal.

The agent does the coding work. The workspace organizes how you launch it, which configuration folder it uses, where it runs, and how multiple sessions are displayed. You can use Codex for one task, Claude Code for another, or keep both visible while working across different projects and company accounts.

The application also gives you a dedicated place to manage two optional token-related tools. **RTK** shortens supported command output before an agent reads it. **Microsoft TokenEconomizer** is an agent plugin with mechanisms for project facts, tool context and repeated failures. The workspace exposes their official commands, configuration and status, with previews and verification rather than treating an installation message as proof that an integration is active.

The app has no model subscription or API credits of its own. You install and authenticate your preferred agent separately, and that agent continues to use its own provider, plan, permissions and billing. You can use the terminal workspace without enabling either token integration.

## Who is it for?

- **Developers using both Codex CLI and Claude Code** who want a shared desktop interface for their existing tools.
- **Freelancers and consultants** working with different client configurations and sign-ins.
- **Developers with personal and company accounts** who want clearly named account profiles and separate agent configuration folders.
- **People running several coding sessions** who prefer tabs, split views or a grid instead of managing many unrelated terminal windows.
- **Users evaluating RTK or TokenEconomizer** who want to inspect their setup, see what a change will run, and understand what the reported metrics mean.
- **Open-source contributors** who want a small native shell around a React interface, with the backend rules separated into a Rust core.

A typical session is: **choose a folder → choose an agent and account → review the command → open the terminal → work with the agent**.

## Download and installation

The [latest release](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/latest) contains installers, release notes, screenshots and SHA-256 checksums. Match the installer to your operating system and CPU architecture.

| Platform | What to look for in release Assets | Installation |
| --- | --- | --- |
| macOS · Apple silicon / M-series | `.dmg`, ARM64 / `aarch64` | Open the disk image and drag the application into Applications. |
| Windows · x64 | `.exe` setup or `.msi` | Run the installer for your system. |
| Linux · x64 | `.deb`, `.rpm` or `.AppImage` | Use the package for your distribution, or the portable AppImage where supported. |
| Build from source | Source ZIP or Git checkout | Follow the development instructions near the end of this README. |

Use the assets actually attached to the release; an operating-system name in the roadmap is not a downloadable installer. macOS Intel and Windows/Linux ARM64 binaries are not included in the current build matrix.

The macOS package uses an **ad-hoc signature**. It has no Apple Developer ID signature or notarization, so macOS can require explicit approval in Privacy & Security. See the [installation guide](docs/GETTING_STARTED.md). Windows packages are not presented as Authenticode-signed releases.

### What you need before opening a coding session

| Component | When it is needed |
| --- | --- |
| [OpenAI Codex CLI](https://github.com/openai/codex) | To launch Codex sessions. Install it and complete its own sign-in flow. |
| [Claude Code](https://code.claude.com/docs/en/overview) | To launch Claude sessions. Install it and complete its own sign-in flow. |
| An existing project folder | The agent's working directory. The Terminal page lets you select it from your computer. |
| Git | Used by integration setup and update checks, and normally by coding projects. |
| Python 3.10 or newer | Required by the TokenEconomizer integration. |
| [RTK](https://github.com/rtk-ai/rtk) | Optional; the Integrations page provides setup controls. |
| [Microsoft TokenEconomizer](https://github.com/microsoft/TokenEconomizer) | Optional; the Integrations page manages the official plugin. |

The app can detect a missing CLI, but it does not include Codex or Claude binaries, provider subscriptions, API keys or model credits. Internet access is needed for provider-backed agent work and for downloading or updating integrations.

### Install or update the agent CLIs from a terminal

Open **Instructions** to find setup steps for all four tools. The RTK and TokenEconomizer guides lead to **Integrations**, where the account and agent determine which setup actions are available.

![RTK and TokenEconomizer setup instructions in English](docs/images/integration-instructions-en.jpg)

If **Diagnostics** reports a CLI as missing, select **Install instructions** to copy the official command for your operating system and open the vendor's installation guide. The app shows the commands; you run them in your terminal and complete sign-in with the provider.

![The English Codex CLI installation dialog in Diagnostics](docs/images/install-codex-en.jpg)

[See the Claude Code installation dialog](docs/images/install-claude-en.jpg).

**Codex CLI**

- macOS or Linux: `curl -fsSL https://chatgpt.com/codex/install.sh | sh`
- Windows: `npm install -g @openai/codex@latest` (requires Node.js and npm)
- Update: run `codex update` in a terminal.

**Claude Code**

- macOS or Linux: `curl -fsSL https://claude.ai/install.sh | bash`
- Windows PowerShell: `irm https://claude.ai/install.ps1 | iex`
- Update: the native installer updates in the background; run `claude update` for a manual update. Homebrew and WinGet installs use their package manager's upgrade command.

These commands and update behavior are controlled by OpenAI and Anthropic and may change. The links in **Diagnostics** open the current official instructions. The Workspace checks versions when you request a check; it does not install CLIs silently. Its own release check is informational: replacing the desktop app still requires downloading and installing a release. The macOS build is not notarized and the release workflow does not yet publish signed app-update metadata, so unattended app updates are not enabled.

## Your first session, step by step

1. **Open Overview.** Select **Check again**. The app checks the tools available on this computer and shows the detected version, executable path and agent sign-in state when available.
2. **Open Terminal.** Select **Codex CLI** or **Claude Code**.
3. **Choose an account.** Use **Default** for the agent's usual configuration, or choose a saved company account.
4. **Choose a project folder.** This becomes the working directory for the new process. Selecting a folder does not create a project template or Git worktree.
5. **Choose how to start.** Open a new session, continue the last session, or let the CLI present its history picker.
6. **Choose the available options.** Keep the CLI defaults or select a supported model and effort level. Use Work or Plan when the installed agent exposes the required capability.
7. **Optionally write the first message.** For a new session, the app can pass this message to the agent when launching it.
8. **Read the command preview.** Check the executable, arguments and any account-specific environment variable before starting.
9. **Select Open session.** The agent runs in the integrated terminal, where you interact with its normal prompts, approvals and output.

When a required tool is missing or its capabilities cannot be read, the app shows that state. An unavailable model list is not replaced with invented model names. The exact choices depend on the CLI version installed on your machine.

## What each screen does

| Screen | What you do there |
| --- | --- |
| **Overview** | Inspect detected tools, paths, versions, agent sign-in status and RTK readings, and reopen a recent project. The TokenEconomizer card reads the plugin installation for each agent in the default account, including manual installs, and flags a missing Python prerequisite. Check again refreshes the tools and integrations. |
| **Projects** | Open an existing folder or create a new one, keep favorites and search the list. For each project: organize the agent instructions (`AGENTS.md`, with `CLAUDE.md` pointing to it), see how much context they take, save progress checkpoints, hand a checkpoint to the other agent for review, read Git status, diffs, branches and commits, add attachments, and back up or restore the project as a ZIP. |
| **Terminal** | Launch and use agent sessions, choose accounts and folders, change terminal layouts, filter sessions and manage terminal appearance. |
| **Worktrees** | Create one Git worktree per agent and task, open a session in it, compare its branch with the base branch, remove it safely and clean up stale entries. |
| **Integrations** | Inspect and manage RTK and Microsoft TokenEconomizer. Choose the account before making an account-specific change. |
| **Library** | Browse ready-made prompts and your own, mark favorites, start a session with a prompt, or add it to a project as a skill that both agents can use. |
| **Instructions** | Find setup commands for Codex CLI, Claude Code and RTK. Follow the TokenEconomizer checklist for Python, Git, agent sign-in, hook review, and plugin updates. |
| **Diagnostics** | See system and tool versions, open official installation commands when a CLI is missing, run the `codex doctor` and `claude doctor` checks, check versions on request, update the CLIs through their own commands and copy or save a report with personal data removed. |
| **Settings** | Choose appearance, language, terminal defaults and where new sessions open, read the keyboard shortcuts, see what stays private, reset interface preferences, import from version 1, and read About. |

Press `⌘K` on macOS or `Ctrl+Shift+P` on Windows and Linux to open the command palette. Search for a page, action, theme, language or project by name.

![Command palette in English](docs/images/command-palette-en.png)

## Projects, checkpoints, worktrees and the prompt library

### Projects

A project is a folder you work in, kept in a list with favorites and search. Open an existing folder or create a new one; the new-project dialog shows the folder tree it will create before anything is written.

**Organize…** adds the files both agents read. `AGENTS.md` holds the instructions, `CLAUDE.md` imports it so the text is written once, a progress file keeps the checkpoints, and five skills (start here, plan a change, continue work, wrap up, quick summary) are installed for both agents. Every change is listed before it is made, and any file it replaces is first copied to a dated folder under `DOCS/LEGACY`.

Each project then has five tabs:

| Tab | What it shows |
| --- | --- |
| **Overview** | The agent, model, effort, mode and account for this project, and three ways to start: continue where it stopped, a new session, or the agent's last session. |
| **Context** | Which instruction files each agent loads at every session start, their size and an estimate in tokens, and warnings such as a line that looks like a key. |
| **Progress** | Checkpoints and the hand-off between agents (below). |
| **Git** | A read-only view of status, diffs, branches and recent commits. The app never commits, merges or pushes. |
| **Files** | Attachments the agents can read, and a ZIP backup and restore. Backups leave out dependencies, build output, caches, the Git history and secret files; restoring never overwrites an existing folder. |

![A sample project with the blue interface and agent controls](docs/images/projects-en.png)

### Checkpoints and hand-off

A checkpoint records the files changed, tests and results, decisions, open problems and the one concrete next step. It is added to the end of the project's progress file. From the same form you can **save and continue with the other agent**, or **save and ask the other agent to review**: the review opens in Plan mode (read-only), so it checks the work without changing files. **Continue where it stopped** opens a new session that first reads the instructions and the progress file. Old checkpoints can be compacted into the legacy folder so the file stays short.

![The checkpoint editor with a sample next step](docs/images/checkpoint-en.png)

### Worktrees

A worktree is a second folder of the same repository on its own branch. Choose a project, an agent and a task name, and the app creates `<project>-<agent>-<task>` on the branch `aiw/<agent>-<task>`, starting from the last commit. It warns first when the main folder has uncommitted changes, because those do not go into the worktree. From the list you can open Codex or Claude in any worktree, compare its branch with the base branch, remove it (the branch is kept) and clean up entries whose folder was deleted outside the app.

![The worktree manager with an example repository selected](docs/images/worktrees-en.png)

### Prompt library

The library has 21 ready-made prompts in your language, in six categories (quality, fixing, building, web, planning and sessions), plus any you write yourself. Mark favorites, copy a prompt, start a session with it, or add it to a project as a skill: the same text is written for Codex (`.agents/skills`) and Claude Code (`.claude/skills`).

![The prompt library with a built-in prompt selected](docs/images/library-en.png)

## Working with Codex CLI and Claude Code

### Session launch options

The workspace reads capabilities from the installed tools, prepares a launch specification in the backend and displays it in the interface. The available controls include:

- **Agent:** Codex CLI or Claude Code.
- **Account:** Default or a named saved configuration.
- **Project folder:** the directory in which the agent will run.
- **Start:** new, continue the last session, or the agent's history picker.
- **Mode:** Work or Plan, when supported. Codex planning uses its read-only sandbox option; Claude planning uses its plan permission mode.
- **Model and effort:** choices obtained from the installed agent's supported interface. Leaving a field at CLI default delegates that choice to the agent.
- **First message:** an optional initial request for a new session.
- **Open in:** the integrated terminal, or a detected system terminal where available.

History and continuation are handled by the agent CLI. The workspace does not create an independent cloud transcript service or copy one agent's conversation into the other. To pass work between agents, save a checkpoint on the Projects page: it goes to the project's progress file (`DOCS/PROGRESS.md` in English projects, named in the project's language), and the app can open the other agent with a request to review it.

### Parallel sessions and layouts

You can open another agent session without closing the first one. Each integrated session has its own process, selected folder and launch-time account context. The workspace offers three display modes:

| Layout | Useful when |
| --- | --- |
| **Tabs** | You want one large active terminal and quick access to the others. |
| **Side by side** | You want to compare two agents or watch separate tasks together. |
| **Grid** | You want an overview of several active terminals. |

Session filters let you narrow the view by agent, account, project or active state. Filtering changes what is displayed; it does not stop hidden sessions. Switching to Overview or Integrations also keeps the current terminal sessions running within the open app.

Closing a running terminal session requests that its process stop. Treat closing a tab as an action on that session, not simply hiding a view. The app does not promise automatic restoration of live terminal processes after quitting and reopening; use the agent's continuation/history features for subsequent launches.

### Example: two agents for one development task

You can open Codex in one project folder to implement a change and Claude Code in another folder to investigate a related issue. Give each agent a concrete request and review their results in their respective terminals.

If both processes work on the same files, they can interfere with each other. For isolated parallel changes, open **Worktrees**, create one worktree per agent and task, and start each session from its own worktree. Each worktree gets its own folder and branch (`aiw/<agent>-<task>`). The page compares each branch with the base branch; merging the agents' work stays with you and Git.

### System terminals

The app can offer a detected system terminal as an alternative to the embedded terminal. On macOS, this includes Terminal and its available profiles. Profile names are loaded when requested. The selected account variables and project directory are included in the launch plan.

System-terminal sessions run outside the workspace's integrated tab display. Availability and behavior depend on the operating system and the terminal application detected on that computer.

![Terminal launch controls in English](docs/images/terminal-en.png)

## Separate accounts for companies and clients

An account in AI Assistant Workspace is a named configuration profile, with a color and optional configuration folders for the two agents. The app launches the official CLI with the relevant folder variable:

| Agent | Variable used for a saved account | Example folder |
| --- | --- | --- |
| Codex CLI | `CODEX_HOME` | `~/.codex-company-a` |
| Claude Code | `CLAUDE_CONFIG_DIR` | `~/.claude-company-a` |

For another company, choose another pair of folders, such as `~/.codex-company-b` and `~/.claude-company-b`. The account editor can suggest names and lets you select custom absolute folders. It validates conflicts with other saved accounts and the default configuration folders.

### Account workflow

1. Open **Manage accounts** from Terminal or Integrations.
2. Add a named account and choose its color.
3. Review or customize its Codex and Claude configuration folders.
4. Save the account.
5. Use the account's sign-in control for the relevant agent. The app starts the official login command in a terminal; complete the provider's normal authentication flow.
6. Check the reported sign-in state, return to Terminal and choose that account for the new session.

The app can expose the agent's supported sign-in methods, such as the default browser flow or Codex device authentication. The provider and installed CLI determine which methods work for your environment.

Account selection is part of a new session's launch. Selecting Company B for the next session does not reconfigure a Company A process that is already running. This lets separate account contexts coexist without repeatedly using a global sign-out operation.

### What account separation covers

Separate configuration folders help keep agent settings and sign-in contexts organized. They do **not** create a full security sandbox. Environment variables can override a folder's normal authentication behavior, and operating-system credential storage can also affect account isolation. The app reports relevant override variable names without displaying their secret values.

Confirm the displayed account and provider identity before opening a sensitive company project. Real-account macOS Keychain isolation still needs broader end-to-end validation. The app does not promise tenant isolation equivalent to separate operating-system users or virtual machines.

## RTK: shorter command output and visible setup

RTK is an optional tool used to reduce the volume of supported shell-command output that an agent reads. Its own hooks and command handling determine when that reduction happens. AI Assistant Workspace manages the integration and displays RTK's reported state; it does not estimate savings by counting characters in the desktop interface.

### What the RTK panel provides

- Detection of the RTK executable, version and path.
- Verification that the detected program is the expected RTK tool.
- Available setup methods, including supported package managers where detected.
- Installation, update and removal controls using the available method.
- Separate Claude and Codex hook states for the selected account.
- A preview of hook enable/disable changes.
- Backups of affected configuration files and an Undo path for the hook change.
- Verification through RTK's own status output after a change.
- Readings from `rtk gain`, including reported commands and token reduction.

### How a hook change works

The normal sequence is **choose the account → request the change → review RTK's preview → approve it → back up affected files → run the official command → check the resulting hook state**.

Canceling the preview does not apply the hook change. After applying it, inspect the verification result. A successful process exit and a confirmed active hook are separate observations; the interface keeps that distinction visible. Where available, Undo restores the files saved for that change and creates a safety backup for the restoration.

An agent can still require its own approval before trusting a newly installed hook. The app does not silently answer that trust prompt on your behalf. A missing or broken RTK installation also does not become a prerequisite for launching an ordinary agent session.

### Understanding the numbers

RTK's commands, input/output counts, saved tokens and reduction percentages come from RTK's reports. They describe the activity RTK observed. They are not a measurement of all provider billing, a promise of a fixed percentage reduction or proof of money saved.

Update discovery is requested through the interface. The app uses upstream information and the detected installation method rather than silently replacing your RTK executable on startup.

![RTK integration controls in English](docs/images/integrations-en.png)

## Microsoft TokenEconomizer: plugin setup and project controls

TokenEconomizer is managed as the **official Microsoft plugin** for the chosen agent and account. The app maintains a local clone of the official repository in its data folder and uses the agents' own marketplace/plugin commands to manage the installation.

Before installation, the panel checks the prerequisites, including Python 3.10+ and Git. It displays the local clone state, agent plugin state and relevant diagnostic information. Installation and update operations show their steps; a failed step stops the sequence rather than allowing later steps to imply success.

### What the integration manages

| Area | What you can inspect or change |
| --- | --- |
| **Plugin installation** | Install, update or remove the plugin for the selected agent/account using official commands. |
| **Diagnostics** | Read plugin state and the output of `te doctor`, `te status --json` and configuration checks where available. |
| **Project scope** | Select the project whose effective TokenEconomizer configuration and ledger you want to inspect. |
| **Global scope** | Apply supported settings globally when that scope is selected. |
| **Micro-skills** | Configure the supported project-fact and distillation modes. |
| **Tool pruning** | Inspect proposals, apply a proposal or restore tools through the plugin's commands. |
| **Loop guard** | Configure the supported repeated-failure intervention mode. |
| **Claude tool catalog** | Refresh the catalog through the plugin's command when needed. |
| **Profiles** | Apply a documented combination of supported settings and read the effective values back afterward. |

### The three profiles

The profile buttons map to explicit TokenEconomizer settings:

| Profile | Micro-skills | Tool pruning | Loop guard |
| --- | --- | --- | --- |
| **Economy** | `envfacts` | `propose` | `off` |
| **Balanced** | `envfacts` | `auto` | `nudge` |
| **Full** | `envfacts+distiller` | `auto` | `nudge` |

The interface identifies settings that can call a model. In the current integration, distillation modes and loop-guard nudges can introduce additional model usage. A profile is a configuration preset, not a guaranteed ranking of price, quality or financial savings.

After applying settings, the app reads the effective configuration again. It can show a custom configuration when the values do not match one of the named presets. This keeps the displayed result tied to the tool's actual state.

### Accounts, shared state and hook approval

Plugin installation is managed per agent and account. TokenEconomizer's own learned state can be shared by repository under `~/.tokeneconomizer`; choosing a different account does not promise a separate learning database. Review this behavior before applying the integration to company repositories.

The agent can ask you to approve plugin hooks during the first real session. Complete that approval inside the agent when you intend to trust the plugin. Installing a marketplace entry alone does not prove that every hook has already run successfully.

### The token ledger

The TokenEconomizer panel can show session counts, effective tokens, plugin overhead and related diagnostics returned by the plugin. These values are a usage ledger. The application does not relabel plugin overhead as savings or convert the ledger into an invented monetary saving.

The current capture environment had Python 3.9.6, so the screenshot correctly shows the unmet Python requirement. It is an example of the app reporting a prerequisite failure, not an example of a completed plugin installation.

![TokenEconomizer requirements and account controls in English](docs/images/tokeneconomizer-en.png)

## Appearance, languages and keyboard navigation

The main toolbar and the Settings page provide language and appearance controls. English is the default language. The interface also includes Brazilian Portuguese, Spanish, French, German, Italian, Japanese, Korean, Russian and Simplified Chinese, with an Automatic option based on system languages.

Appearance options include system/light/dark/black window themes and accent colors, all of them also on the Settings page. Integrated terminals have their own appearance controls: eight terminal themes, font choices, font sizes from 10 to 22, block/bar/underline cursors and cursor blinking. You can hide the new-session panel after opening a session, collapse the sidebar or enter focus mode to give the terminals more space.

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| Open sidebar pages in order | `⌘1` through `⌘9` | `Ctrl+1` through `Ctrl+9` |
| Toggle sidebar | `Ctrl+⌘S` | `Ctrl+Shift+S` |
| Toggle terminal focus mode | `Shift+⌘F` | `Ctrl+Shift+F` |
| Open the command palette | `⌘K` | `Ctrl+Shift+P` |
| Open Settings | `⌘,` | `Ctrl+,` |

Integrated terminals let these shortcuts through to the app; every other key goes to the agent. Plain `Ctrl+K` is left to the shell on Windows and Linux, where it deletes to the end of the line.

![Settings: theme, accent color, sidebar and language](docs/images/settings-en.png)

The interface also responds to relevant system contrast and reduced-motion preferences. Native translation review and broader accessibility testing remain ongoing work.

![About AI Assistant Workspace](docs/images/about-en.png)

## Local data, network activity and permissions

Application state and integration backups are stored locally. The default application data directories are:

| Operating system | Application data folder |
| --- | --- |
| macOS | `~/Library/Application Support/AI Assistant Workspace` |
| Windows | The platform's application data directory under `AI Assistant Workspace` |
| Linux | The platform data directory under `ai-assistant-workspace`, normally `$XDG_DATA_HOME/ai-assistant-workspace` |

The `AIW_DATA_DIR` environment variable can override the workspace's data directory. Agent configuration folders, agent session history and provider credentials remain governed by the agents and their selected configuration locations. Interface preferences, such as theme and terminal layout, are stored locally by the interface.

The workspace has no model endpoint or API key of its own. When you launch Codex or Claude, that process can read the selected project and communicate with its provider according to the agent's permissions and configuration. Integration install/update commands contact their upstream services. Local-first storage should therefore not be interpreted as offline model execution or a guarantee that project context never leaves the computer.

The app collects no telemetry. It goes online only when you ask:

- **Update checks** on the Diagnostics page read the version tags of the official repositories with `git ls-remote`. Nothing about you or your projects is sent.
- **Diagnostic reports** replace credentials, e-mail addresses and your home folder before you copy or save them.
- **Project backups** are ZIP files saved where you choose. The preview leaves out `.env`, `.git` and `node_modules`, and points out any file whose content looks like a password, key or token, with the line, so you can leave it out too. Those files are left out by default.

![Diagnostics with tool versions and update controls](docs/images/diagnostics-en.png)

The backend prepares executable paths and argument lists, validates supported options and keeps the interface from directly choosing arbitrary integration commands. macOS system-terminal launching has a dedicated quoted-script path, with regression tests for shell argument escaping. For implementation details, see the original [security notes](docs/seguranca.md) and [design decisions](docs/decisoes.md).

## What changed in 1.1.0

1.1.0 is a stability and performance release on top of 1.0.0:

- **Drag files into a session.** Drop a ZIP, an image, a folder or several files on a terminal and their paths are typed in, escaped as Terminal on macOS does. Claude Code reads a dropped image as an attachment.
- The app no longer waits indefinitely at start-up when a shell start-up file leaves a background process running.
- A program that stops reading its input can no longer freeze the window or the other terminal sessions.
- Favorites, own prompts, projects and accounts changed at the same moment are all saved.
- Session tabs stay correct when sessions start or end while you work elsewhere in the app.
- Terminal output is delivered in fewer, larger messages, the command preview no longer starts the agent on every key, and resizing the window redraws each terminal at most once per frame.

See the [changelog](CHANGELOG.md) for details.

## What changed in 1.0.0

This release includes Projects, Worktrees, Library, Diagnostics and Settings, a command palette, and import from Assistente IA. Diagnostics also makes the official Codex and Claude Code installation commands available to copy. [Changelog](CHANGELOG.md)

The desktop app was exercised with sample projects on Linux and macOS. On macOS, Projects opened a sample Git repository and `⌘K` opened the command palette. Automated tests and lint ran on macOS, Windows and Linux. Importing real macOS preferences, per-account Keychain sign-ins, first-session TokenEconomizer hook approval and authenticated coding sessions remain open validation items.

Diagnostics checks version numbers for the app and its agents. To update the Workspace, download the installer from the [latest release](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/latest). Native Claude Code installations can update in the background.

See the [roadmap](docs/ROADMAP.md), [validation record](docs/VALIDATION.md) and original [feature matrix](docs/matriz-funcionalidades.md) for the evidence and remaining work. Planned features have no promised delivery date.

## Frequently asked questions

### Do I need both agents installed?

You can use the installed agent you prefer. Both CLIs are needed if you want to run both providers from the workspace. The Overview page reports each tool separately.

### Does this include a Codex or Claude subscription?

No subscription, API key or model credit is bundled. Each official CLI uses its own authentication and billing arrangements.

### Does the app replace the agent's approval prompts?

The agent retains its own interactive prompts and permission behavior. The workspace also previews the session command and integration changes it prepares.

### Can two company accounts run at the same time?

The app can launch sessions with different account configuration folders. Check environment overrides and operating-system credential behavior; folder separation is not a full security isolation boundary.

### Can I use it without RTK or TokenEconomizer?

Yes. They are optional integrations. Ordinary agent sessions do not depend on installing a token optimization tool.

### Does it automatically move a conversation from Codex to Claude?

Not the conversation itself: each agent keeps its own history. On the Projects page you can save a progress checkpoint to the project's progress file and open the other agent with a request to review it, and either agent can continue from the latest checkpoint.

### Can I bring my projects from the previous app (Assistente IA)?

Yes. When the app finds version 1's data on the computer, Overview offers to import it; you can also start from **Settings › Previous version**. A preview lists the recent and favorite projects, the folder for new projects, the language and each project's agent, model, effort and mode before anything changes. Passwords, tokens and sign-ins are never read, and version 1's files are left as they were.

### Does it work with two agents in the same repository at once?

Yes, with a worktree for each one. The Worktrees page creates a separate folder and branch per agent and task, so their edits do not collide, and compares each branch with the base when they finish.

### Why does the browser preview not operate like the desktop app?

Backend functions require the Tauri desktop runtime. Opening the frontend in a normal browser does not provide local process, account or integration commands.

### Are the reported savings my actual bill reduction?

RTK reports estimates from the commands it observes. TokenEconomizer reports usage and plugin overhead. The app keeps those readings separate and makes no guaranteed financial-savings claim.

## Build from source

Install **Node.js 22+**, a **current stable Rust toolchain**, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system. The Rust manifest declares a minimum of 1.89; the locked dependency set can require a newer compiler. The local release was built with Node.js 26.15.0 and Rust 1.100.1.

```bash
git clone https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude.git
cd AI-Assistant-Workspace-Codex-Claude/apps/desktop
npm ci
npm run tauri dev
```

Validate and package:

```bash
npm run build
npm test
cd src-tauri
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cd ..
npm run tauri build
```

### Repository structure

```text
apps/desktop/
  src/                    React interface, translations, terminal UI and tests
  src-tauri/
    core/                 Rust rules for accounts, agents, integrations and files
    src/                  Tauri commands, native shell and pseudo-terminals
    icons/                Application icons
    tauri.conf.json       Desktop identity, version and packaging configuration
docs/                     Guides, roadmap, original decisions and test evidence
.github/workflows/        Cross-platform CI and installer build workflow
```

The React interface requests operations through Tauri IPC. The Rust core handles the rules for launch plans, account folders, integration commands, state and backups. Native pseudo-terminals carry input/output between the agent process and xterm.js in the interface.

The CI checks frontend types/tests, Rust formatting/lint/tests and app compilation on macOS, Windows and Linux. The release workflow packages platform installers and creates checksums. Available release assets are the result of successful package jobs; the read-only build workflow does not publish a GitHub release by itself.

## Documentation, support and contribution

- [Getting started](docs/GETTING_STARTED.md): installation, first launch and troubleshooting.
- [Roadmap](docs/ROADMAP.md): current scope and the checks still open.
- [Validation](docs/VALIDATION.md): local checks and their practical limits.
- [Changelog](CHANGELOG.md): release contents and packaging fixes.
- [Contributing](CONTRIBUTING.md): development workflow and contribution expectations.
- [Security policy](SECURITY.md): private vulnerability reporting.
- [Support](SUPPORT.md): information to include in a bug report.

The release screenshots were captured on macOS with the app in English, the blue accent, and a sample project where applicable.

Original engineering documents are preserved in Brazilian Portuguese: [architecture](docs/arquitetura.md), [decisions](docs/decisoes.md), [integration research and evidence](docs/integracoes.md), [security](docs/seguranca.md) and the [feature matrix](docs/matriz-funcionalidades.md).

When reporting an issue, include the app version, operating system, CPU architecture, agent/integration versions, reproduction steps and a sanitized error message. **Diagnostics › Create report…** gathers the versions and checks with personal data already removed. Remove credentials, private account paths and company code from logs and screenshots.

## License and author

**AI Assistant Workspace** is an independent open-source project developed by **Anglerson**, distributed under the [MIT license](LICENSE).

It is not affiliated with or endorsed by OpenAI, Anthropic or Microsoft. Product names and trademarks belong to their respective owners.

[anglerson.com.br](https://anglerson.com.br) · [Support development](https://pixgg.com/Anglerson) · [GitHub releases](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases)
