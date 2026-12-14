# Evidências da Fase 5 (RTK)

Data: 13/12/2026. Ambiente: Linux x86_64 (Ubuntu 24.04), Rust 1.97.0, Node.js 22.23.5, WebKitGTK 2.52.6. RTK compilado do repositório oficial (`github.com/rtk-ai/rtk`, `cargo build --release --locked`) em duas versões: o `develop` 771733e (0.49.0 no `Cargo.toml`, usado no app real abaixo) e a release `v1.3.0` (`master` b3693b4), que é a versão que as pessoas instalam. Uma primeira versão deste arquivo chamava o 771733e de `master`; o `git ls-remote` mostrou que a branch padrão do RTK é a `develop` e que a `master` aponta para a tag `v1.3.0`. Todos os testes manuais usaram uma pasta pessoal temporária (`HOME` trocado), nunca a configuração real de alguém.

## Saídas reais guardadas

Pasta `rtk-2026-12-13/`, com os caminhos trocados por `/HOME`:

| Arquivo | Comando |
|---|---|
| `version.txt` | `rtk --version` |
| `init-help.txt` | `rtk init --help` |
| `gain-all.json` | `rtk gain --all --format json` depois de `rtk git status` e `rtk ls` |
| `dry-run-claude.txt`, `dry-run-claude-auto-patch.txt`, `dry-run-codex.txt` | prévias de ativação |
| `dry-run-uninstall-claude.txt`, `dry-run-uninstall-codex.txt` | prévias de desativação |
| `init-claude-no-tty.txt` | `rtk init -g` sem terminal: diz "hook registered" e não altera o `settings.json` |
| `init-claude-auto-patch.txt`, `init-codex.txt` | ativação real |
| `uninstall-claude.txt`, `uninstall-codex.txt` | desativação real |
| `show-claude-active.txt`, `show-claude-partial.txt`, `show-claude-inactive.txt` | `rtk init --show` nos três estados |
| `show-codex-active.txt`, `show-codex-inactive.txt` | `rtk init --codex --show` |

## RTK 1.3.0 (release)

Pasta `rtk-v1.3.0-2026-12-13/`. O roteiro `rtk_evidence.sh` rodou os mesmos passos nas duas versões, cada uma numa pasta pessoal nova com `settings.json` e `CLAUDE.md` próprios. Comparando arquivo por arquivo, a única diferença foi o `--version` (`rtk 1.3.0` contra `rtk 0.49.0`).

Arquivos novos em relação à pasta anterior:

| Arquivo | Comando |
|---|---|
| `show-claude-after-uninstall.txt`, `show-codex-after-uninstall.txt` | `--show` depois de desativar: o app lê "Off" |
| `settings-before.json`, `settings-active.json`, `settings-after-uninstall.json` | o `settings.json` em cada etapa |
| `files-written.txt` | arquivos criados, alterados e removidos por cada ação, medidos por SHA-256 antes e depois |

O `files-written.txt` mostrou que o RTK grava `settings.json.bak` e `hooks.json.bak` sem citá-los na prévia. Esses dois arquivos passaram a entrar no backup, e o teste de restauração confere que o `.bak` criado pela mudança some no "Desfazer".

No `--show` rodado a partir da pasta pessoal, o `~/.codex` também aparece como pasta "local" (`[ok] Local hook: .codex/hooks.json`). O app só considera as linhas "Global", e o teste com essa saída dá "Active".

## Instalar, atualizar e remover pelo app (Xvfb 1280×820)

O app foi aberto sem nenhum `rtk` no `PATH`, com uma pasta pessoal nova e um `CARGO_HOME` só para o teste.

1. **Sem RTK.** "Not found", com o Cargo encontrado no sistema (`cargo install --git https://github.com/rtk-ai/rtk --branch master rtk` e botão "Install") e o script oficial só para copiar. O Homebrew não existe nesta máquina e não apareceu.
2. **Instalar.** O diálogo mostrou o comando e só rodou depois de "Run". O terminal dentro do diálogo mostrou a compilação real (`rtk v1.3.0 (…?branch=master#b3693b49)`, 4 min 16 s). Resultado: "Installed: rtk 1.3.0, at …/bin/rtk. Confirmed by RTK's own check (rtk gain)".
3. **Painel.** "Installed with: Cargo", Claude e Codex "Off".
4. **Procurar atualização.** "Up to date (1.3.0)", lido das tags oficiais.
5. **Atualizar.** O Cargo respondeu "Ignored package `rtk v1.3.0 …` is already installed" e o app mostrou "Still rtk 1.3.0. Nothing newer was installed."
6. **Remover.** `cargo uninstall rtk` mostrou "Removing …/bin/rtk", e o app conferiu "Removed. There is no rtk on the PATH any more."

Imagens: `fase5-rtk-nao-instalado.png`, `fase5-rtk-instalado-pelo-app.png`, `fase5-rtk-instalado-cargo.png`, `fase5-rtk-removido.png`.

Antes de usar o mesmo comando para atualizar pelo Cargo, um teste com um pacote Git local confirmou o comportamento do Cargo 1.97: depois de um commit novo na branch, ele reinstala ("Replaced package"); sem commit novo, responde "already installed" e sai com código 0.

## Verificações

| Verificação | Comando (em `apps/desktop`) | Resultado |
|---|---|---|
| Tipos da interface | `npm run typecheck` | sem erros |
| Testes da interface | `npm test` | 10 arquivos, 70 testes, todos passaram |
| Formatação Rust | `cargo fmt --all --check` (em `src-tauri`) | sem diferenças |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` | sem avisos |
| Testes Rust | `cargo test --workspace --locked` | 75 testes, todos passaram |
| App compilado | `npx tauri build --debug --no-bundle` | binário gerado |

## App real com o RTK real (Xvfb 1280×820)

1. **Integrações.** RTK 0.49.0 encontrado, identidade confirmada por `rtk gain`, Claude e Codex "Off" (lido do `--show`).
2. **Prévia do Claude.** Comando exato `rtk init -g --auto-patch`, a prévia do próprio RTK e os 4 arquivos do backup (`settings.json` 37 bytes, `CLAUDE.md` 22 bytes, `RTK.md` novo, `~/.config/rtk/filters.toml` novo). Depois da prévia, o `settings.json` estava idêntico ao original.
3. **Aplicar.** "Done. RTK's own check confirms the change", Claude "Active", backup `20261213-031836-rtk-enable-claude`. O `settings.json` recebeu o hook `rtk hook claude`.
4. **Desfazer.** "Restored: 2 files put back, 2 files created by the change removed". O `settings.json` voltou idêntico ao original, inclusive o `"hooks": {}` que o `--uninstall` do RTK apaga.
5. **Codex.** Prévia `rtk init -g --codex` com `hooks.json`, `AGENTS.md` e `RTK.md`; depois de aplicar, "Active" com o aviso de que o Codex pede confiança no hook.
6. **Visão geral.** Card do RTK com "Claude: Off · Codex: Active" e economia "2 tokens · 2 commands · 100%" vinda do `rtk gain`.

## Testes novos

- `core/src/integrations/rtk.rs` (8): estados do Claude e do Codex a partir das saídas reais; saída desconhecida não vira "ativo"; hook antigo em script é "incompleto"; relatório do `gain`; caminhos das prévias reais; toda flag usada existe no `--help` real; argumentos oficiais.
- `core/tests/rtk.rs` (7): estado completo só com comandos de leitura; outro programa `rtk` nunca recebe `init`; `rtk` quebrado; ativar com prévia, backup, aplicação, verificação e restauração; recusa quando um arquivo mudou depois da prévia (nada roda, nenhum backup); código 0 não basta quando o `--show` discorda; flag ausente recusada antes de qualquer prévia.
- `core/tests/backup.rs` (4) e `core/src/backup.rs` (1): links e pastas recusados; mudanças, criações e remoções detectadas; restauração com permissão original e pasta privada; restauração desfeita; ids que tentam sair da pasta recusados; data UTC.
- `core/src/integrations/rtk.rs` (+3 com o RTK 1.3.0): estados, flags, prévias, `gain` e os `.bak` no backup.
- `core/src/integrations/rtk_setup.rs` (5): método pelo caminho (Homebrew, `rtk-oss`, Linuxbrew, Cargo, script, winget, outro; nome de fórmula que parece opção é recusado); comandos oficiais; versões e tags; comando escolhido pelo estado (instalar só sem RTK, remover só com hooks desligados, outro `rtk` recusado); resultado decidido pela verificação depois.
- `core/tests/rtk_setup.rs` (3): a lista real de tags dá 1.3.0; `git` simulado com versão antiga, igual, `develop` e desconhecida; falha de rede e lista vazia.
- Interface: `rtkView.test.ts` (4), `ChangeDialog.test.tsx` (5), `IntegrationsPage.test.tsx` (7), `SetupDialog.test.tsx` (3).

## Não verificado nesta fase

- macOS e Windows (CI quando a branch for enviada).
- A confiança do hook dentro do Codex: só a interface do Codex mostra e grava isso.
- Homebrew e winget de verdade: esta máquina não tem nenhum dos dois. Os comandos vêm da documentação do RTK e estão nos testes; falta rodar no Mac e no Windows.
