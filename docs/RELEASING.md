# Release process

## GitHub repository listing

Keep the repository's About fields aligned with the actual release:

- Description: `Desktop workspace for OpenAI Codex CLI and Claude Code on macOS, Windows, and Linux. Run agents side by side, manage separate account profiles, Git worktrees, and project checkpoints, and track token usage with RTK and Microsoft TokenEconomizer. Local-first, MIT.`
- Website: `https://anglerson.com.br`
- Topics: `codex-cli`, `claude-code`, `openai-codex`, `anthropic`, `claude`, `ai-coding-assistant`, `ai-agents`, `coding-agent`, `developer-tools`, `desktop-app`, `tauri`, `rust`, `react`, `typescript`, `terminal`, `macos`, `token-optimization`, `rtk`, `tokeneconomizer`, `local-first`.

The README embeds the English product screenshots in `docs/images/`. Include them in release notes with links to the same files so the product workflow is visible on the release page too. The screenshot set must be recaptured from the built app after changing visible UI; do not substitute mockups for captures.

1. Keep `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, local package entries in `Cargo.lock`, and `tauri.conf.json` on the same release version. `npm test` fails when they differ or when `CHANGELOG.md` has no `## <version> — ` heading (`src/release/versions.test.ts`).
2. Update `CHANGELOG.md`, the English docs, screenshots and known limitations. Run the validation commands in the README.
3. Commit the reviewed source and create an annotated `v…` tag. Pushing a tag runs **Release builds** on macOS ARM64, Windows x64 and Linux x64. Manual workflow dispatch is also available.
4. Download each successful `installers-*` artifact, check its platform checksums, and attach the installers and checksums to a draft GitHub release. The workflow has read-only repository permissions and never publishes a release by itself.
5. Include OS/architecture, signature/notarization status, validation results and known issues. Mark beta versions as pre-releases and publish only the assets that built successfully.

The social preview source is `docs/images/social-preview.svg`; the upload-ready image is `social-preview.png` (1280 × 640). Upload it under repository Settings → Social preview. It is separate from the README image.
