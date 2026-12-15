# Getting started

## Install

Open **Assets** on the [1.0.0 Build 2 release](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/releases/tag/v1.0.0-build.2) and choose the installer for your system.

| Platform | Installer |
| --- | --- |
| macOS with Apple silicon (ARM64) | Open the `.dmg` and drag **AI Assistant Workspace** into Applications. This preview uses an ad-hoc signature and has no Apple notarization. [Apple's instructions](https://support.apple.com/en-us/102445) |
| Windows x64 | Run the `.exe` setup or install the `.msi`. Both install the same app. |
| Linux x64 | Use the `.deb` on Debian-family distributions, the `.rpm` on RPM-based distributions, or mark the `.AppImage` as executable and open it. |

Install Codex CLI, Claude Code, or both using their official documentation. Run each agent in your regular terminal and complete its sign-in process. Then open AI Assistant Workspace. English is the default, and the toolbar offers language and appearance controls.

## Start a session

1. Open **Overview** and select **Check again** to detect the tools.
2. Open **Terminal**. Choose a project folder, agent and account.
3. Select a new session, continue the last session, or browse the agent's history. Set the model, effort and work/plan mode when supported by the installed CLI.
4. Review the command preview, then start the session. Use tabs, split or grid layouts to work with both agents.

The app launches your installed CLI. It does not include a paid AI subscription or provide API credits.

## Add a company account

Use the account controls in Terminal to add an account with separate Claude and Codex configuration folders. Complete sign-in through the official CLI in that account's context. A folder boundary is not a complete credential isolation boundary: environment variables and macOS Keychain behavior may be shared. Check the displayed sign-in state before using sensitive company projects.

## Enable token integrations

Open **Integrations** and choose the account first.

- **RTK:** inspect the detected executable, preview hook changes, then apply them. The app creates a backup and checks RTK's own hook status afterward. RTK is optional.
- **TokenEconomizer:** requires Python 3.10+, Git and a supported agent CLI. Review the installation steps and approve hooks inside the agent when requested. Choose a project before applying project settings. Profiles that call a model can incur additional token usage.

The app displays official tool output and status. A missing tool, unsupported version or failed check should be resolved before relying on the integration.

## Troubleshooting

- **Tool not found:** verify it works in your system terminal, restart the app, then check again.
- **Unknown sign-in:** run the official CLI's authentication status command with the same account configuration folder.
- **Empty model list:** CLI capabilities change between versions. Record the installed CLI version when reporting the issue.
- **Projects shows “In progress”:** install Build 2 from the link above. The original build and Build 2 both display version 1.0.0.

See [support](../SUPPORT.md) before sharing logs. Never post credentials, company code or private account paths.
