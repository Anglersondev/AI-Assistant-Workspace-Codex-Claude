# Beta validation

Local checks on macOS ARM64, 2026-12-14:

- Node.js 26.15.0; Rust 1.100.1. Dependencies installed from the committed lockfiles.
- Frontend production build and TypeScript check passed.
- 103 interface tests passed (17 files).
- 106 Rust tests passed across the app and core workspace.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed.
- Release `.app` and `.dmg` built successfully for Apple silicon; macOS bundle uses an ad-hoc signature (no Developer ID or notarization).
- The packaged app was launched from Finder; Overview, Terminal and Integrations were inspected. English screenshots are in `docs/images/`.

Capture environment: RTK 1.3.0 detected, Codex and Claude CLIs not installed, Python 3.9.6 detected and correctly rejected for TokenEconomizer (requires 3.10+). No agent session, sign-in, hook mutation or plugin installation was performed during this check. Screenshots show those actual states.

This validates compilation, automated behavior and basic native UI loading. It does not complete real-account authentication or multi-agent/plugin end-to-end checks. See [the roadmap](ROADMAP.md). GitHub CI results are published under the repository's Actions tab.
