# Fase 10 · Documentação e capturas para a próxima release

Data: 15/12/2026. Ambiente: Linux (Xvfb 1280×820), build de depuração, interface pelo Vite, idioma English. Codex CLI 0.177.4 e Claude Code 2.1.347 instalados e sem login; RTK ausente; Git 2.43.0.

Nada tocou a configuração real: `HOME=/home/demo`, pasta de dados padrão dentro dele (`~/.local/share/ai-assistant-workspace`).

## Versão

- O dono escolheu manter `1.0.0` até decidir lançar (15/12/2026). O código fica em 1.0.0 e o CHANGELOG lista as mudanças em "Unreleased".
- `src/release/versions.test.ts` confere que os 7 lugares (`package.json`, `package-lock.json` em 2 lugares, `tauri.conf.json`, `Cargo.toml` e os 2 pacotes locais do `Cargo.lock`) concordam com o `package.json` e que o CHANGELOG tem `## <versão> — `. Aceita fim de linha CRLF (checkout no Windows). Foi testado também com 1.1.0 antes da decisão.
- O app mostra "Version 1.0.0" na barra lateral e em Diagnóstico.

## Capturas para o README

Projeto de exemplo `hotel-booking` (Git com 5 commits e mudanças sem commit). Tudo feito pela tela:

| Passo | Resultado | Conferido por fora |
|---|---|---|
| Projects › Organize… (English, Essential) | 8 mudanças listadas e "Done: 8 changes made" | `AGENTS.md`, `CLAUDE.md`, `DOCS/PROGRESS.md` e as skills nas duas pastas |
| Progress › Save checkpoint (Claude Code → Codex CLI) | Checkpoint salvo | Seção `## Checkpoint · … · claude → codex` no fim de `DOCS/PROGRESS.md` |
| Git › Diff de `src/booking.ts` | Diff colorido | — |
| Worktrees › Create (Codex, `coupon-discount`; Claude, `room-photos`) | Mensagem com pasta e branch; aviso das 3 mudanças sem commit | `git worktree list`: `hotel-booking-codex-coupon-discount` em `aiw/codex-coupon-discount` e `hotel-booking-claude-room-photos` em `aiw/claude-room-photos` |
| Worktrees › Compare (após um commit no worktree do Codex) | `main...aiw/codex-coupon-discount`: 3 arquivos | — |
| Library › favoritar "Fix a bug" | Estrela no item e no detalhe | — |
| Diagnostics › Check for updates | Codex 0.177.4 e Claude Code 2.1.347 "Up to date"; app "Installed: 1.0.0 · Latest: 1.0.0", "Up to date" | Tags lidas do GitHub com `git ls-remote` |
| Paleta (Ctrl+Shift+P) › "dark" › Enter | Tema escuro aplicado | — |

## Achados e correções

- **Diagnóstico:** na largura padrão (1280 px) os caminhos das ferramentas eram cortados ("/home/demo/.local/…") enquanto a coluna de versão sobrava. Agora as colunas Ferramenta e Versão têm largura fixa e o caminho usa o resto.
- **Inglês:** "Accent colour", "Colours" e "Colour" misturavam grafia britânica com o resto do texto americano ("favorite"). Agora "color" em todo o inglês.

## Verificações

- `tsc --noEmit`; `vitest`: 32 arquivos, 183 testes; `npm run build` (pacote principal 371 kB, gzip 115).
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace`: 185 testes; guarda de shell do CI.
- Zip do código aberto numa pasta vazia e verificado de novo lá.
