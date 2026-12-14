## What changes

## Why

## Checks

- [ ] `npm run typecheck && npm test` in `apps/desktop`
- [ ] `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` in `apps/desktop/src-tauri`
- [ ] Tests added or updated for the changed behavior
- [ ] `docs/` updated (feature matrix, decisions, integrations) when behavior changed
