# Security policy

This project is in beta. Fixes target the latest beta branch; no long-term support window is promised.

Please report suspected vulnerabilities privately through [GitHub private vulnerability reporting](https://github.com/Anglersondev/AI-Assistant-Workspace-Codex-Claude/security/advisories/new). Do not include credentials, private source code or live company account data. Describe the affected version, operating system, reproduction steps and expected impact using a minimal sanitized example.

The workspace starts local CLI processes that can access project files and contact provider services. Separate configuration folders are not a security sandbox. Review agent permissions, integration changes and provider policies before use.

See [the implementation security notes](docs/seguranca.md) for the existing design and constraints.
