# Contributing

Focused bug reports and pull requests are welcome. For larger changes, open an issue first so the scope can be discussed.

## Development

Follow the build instructions in the [README](README.md). Frontend code lives in `apps/desktop/src`; backend rules live in `apps/desktop/src-tauri/core`; the Tauri shell and PTYs live in `apps/desktop/src-tauri/src`.

Before submitting, run the README's frontend build/tests and Rust format, lint and workspace tests. Explain the user-visible change, include relevant validation, and update the docs when behavior changes.

Keep execution arguments structured, keep credentials out of logs, preserve user configuration, and use official CLI output to confirm integration changes. Do not replace pending functionality with simulated success. Screenshots should identify demo data when used.

Original implementation decisions and evidence are preserved in Brazilian Portuguese in `docs/`. New public-facing docs should be in English.

By submitting a contribution, you agree it can be distributed under this repository's MIT license.
