<div align="center">

<img src="apps/desktop/src-tauri/icons/128x128@2x.png" width="96" alt="AI Assistant Workspace icon" />

# AI Assistant Workspace for Codex CLI & Claude Code

**Your AI coding agents. One desktop workspace. Separate company accounts.**

Run OpenAI Codex CLI and Claude Code side by side, manage account-specific configurations, and control token optimization with RTK and Microsoft TokenEconomizer.

[Download the beta](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/tag/v0.1.0-beta.1) · [Getting started](docs/GETTING_STARTED.md) · [Roadmap](docs/ROADMAP.md) · [Website](https://anglerson.com.br)

![MIT license](https://img.shields.io/github/license/Anglersondev/AI-Assistant-Workspace-Codex-Claude)
[![CI](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/actions/workflows/ci.yml/badge.svg)](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/actions/workflows/ci.yml)
![Status: beta](https://img.shields.io/badge/status-beta-5eead4)

</div>

![AI Assistant Workspace overview in English](docs/images/overview-en.png)

## Why this workspace?

Working across clients should not mean signing out every time you switch agents. AI Assistant Workspace brings the official CLIs into a desktop interface with separate configuration folders per account, persistent terminal sessions, and explicit previews before integration changes.

- **Codex CLI + Claude Code:** start a session, continue the last one, or open session history. Choose models, effort and permission options reported by the installed CLI.
- **Parallel terminals:** tabs, side-by-side and grid layouts, session filters, a collapsible sidebar and focus mode. Sessions stay open while you visit other pages.
- **Company accounts:** configure separate `CODEX_HOME` and `CLAUDE_CONFIG_DIR` folders. Sign-in stays with the official agent CLI. Shared environment variables and OS credential storage may still affect isolation; this is not a security sandbox.
- **RTK controls:** detect the correct executable, manage installation, preview hook changes, back up affected files, verify hooks and read `rtk gain` reports.
- **Microsoft TokenEconomizer:** manage the official plugin per agent and account, inspect diagnostics, configure project/global profiles, and view the plugin's token ledger.
- **Make it yours:** light, dark and black themes, accent colors, eight terminal themes, adjustable fonts and cursor styles, and ten interface languages. English is the default.

**Beta scope:** projects, Git worktrees, the prompt library, expanded diagnostics and migration are still in development. Their navigation entries are placeholders. See the [roadmap](docs/ROADMAP.md) and the original [feature matrix](docs/matriz-funcionalidades.md) for evidence and remaining checks.

## Download and run

Get available installers from the [v0.1.0-beta.1 pre-release](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/tag/v0.1.0-beta.1). Match the asset to your operating system and CPU architecture; source archives are not installers.

The beta macOS build is not Developer ID signed or notarized. macOS may require explicit approval to open it. See [installation and first session](docs/GETTING_STARTED.md).

Install and sign in to [OpenAI Codex CLI](https://github.com/openai/codex) and/or [Claude Code](https://code.claude.com/docs/en/overview) separately. Their subscriptions, authentication and network behavior remain their own. Python 3.10+ and Git are needed for TokenEconomizer; RTK is optional.

## Screenshots

Captured from the desktop app in English. Installation and account states reflect the capture environment; no token savings or agent sessions are fabricated.

| Terminal workspace | RTK and TokenEconomizer |
| --- | --- |
| ![Terminal session controls in English](docs/images/terminal-en.png) | ![Integrations in English](docs/images/integrations-en.png) |

<details>
<summary>TokenEconomizer requirements and account controls</summary>

![TokenEconomizer setup checks in English](docs/images/tokeneconomizer-en.png)

</details>

## Local-first, with explicit control

The workspace has no bundled model service or API key of its own. Configuration and backups stay on your computer. Starting an agent can send project context to that agent's provider, and installation/update commands contact their upstream services. Review the agent's permissions and the command preview before proceeding.

RTK savings are estimates reported by RTK. TokenEconomizer's ledger records token usage and plugin overhead, not money saved. Neither is a guarantee of lower cost.

## Build from source

Use Node.js 22+, a current stable Rust toolchain (the manifest declares Rust 1.85 as its minimum), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. Locked dependencies may require a newer Rust compiler than the manifest minimum.

```bash
git clone https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude.git
cd AI-Assistant-Workspace-Codex-Claude/apps/desktop
npm ci
npm run tauri dev
```

To validate and package:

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

Built with **Tauri 2 · Rust · React · TypeScript · Vite · Tailwind CSS · xterm.js**. The CI workflow checks macOS, Windows and Linux; platform availability is determined by the actual release assets and successful build runs.

## Documentation and community

- [Getting started](docs/GETTING_STARTED.md) · [Roadmap and limitations](docs/ROADMAP.md) · [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md) · [Support](SUPPORT.md)
- Original engineering notes (Brazilian Portuguese): [architecture](docs/arquitetura.md), [decisions](docs/decisoes.md), [security](docs/seguranca.md), [integration evidence](docs/integracoes.md), [feature matrix](docs/matriz-funcionalidades.md)

Independent open-source project, developed by **Anglerson**. Not affiliated with or endorsed by OpenAI, Anthropic or Microsoft. Product names belong to their respective owners.

[MIT](LICENSE) · [anglerson.com.br](https://anglerson.com.br) · [Support development](https://pixgg.com/Anglerson)
