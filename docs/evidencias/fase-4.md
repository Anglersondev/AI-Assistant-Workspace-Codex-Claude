# Evidências da Fase 4

Data: 13/12/2026. Ambiente: Linux x86_64 (Ubuntu 24.04), Rust 1.97.0, Node.js 22.23.5, WebKitGTK 2.52.6, Codex CLI 0.177.4 e Claude Code 2.1.346 instalados de verdade, sem login.

| Verificação | Comando (em `apps/desktop`) | Resultado |
|---|---|---|
| Tipos da interface | `npm run typecheck` | sem erros |
| Testes da interface | `npm test` | 6 arquivos, 51 testes, todos passaram |
| Build da interface | `npm run build` | JS inicial 296 kB (94 kB gzip); xterm.js em arquivo separado de 333 kB, carregado só ao abrir uma sessão |
| Formatação Rust | `cargo fmt --all --check` (em `src-tauri`) | sem diferenças |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` | sem avisos |
| Testes Rust | `cargo test --workspace --locked` | 44 testes, todos passaram |
| App compilado | `npx tauri build --debug --no-bundle` | binário gerado |

## App real (Xvfb 1280×820, comandado com `xdotool`)

1. **Visão geral.** Versões e caminhos reais do Codex e do Claude, e a linha "Sign-in" com "Signed out" nos dois, lida de `codex login status` e `claude auth status --json`.
2. **Terminal.** Escolha da pasta pelo diálogo nativo; a prévia mostrou o comando exato antes de abrir:
   - Codex, modo Trabalho: `codex --cd /tmp --ask-for-approval on-request --sandbox workspace-write`
   - Codex, modo Planejar: `codex --cd /tmp --ask-for-approval on-request --sandbox read-only`
   - Claude, modo Trabalho: `claude` (sem flag de permissão, D-05), com a pasta como diretório de trabalho.
3. **Modelos.** A lista de modelos do Codex veio de `codex debug models` da versão instalada; nada fixo no código.
4. **Sessão do Codex.** O Codex 0.177.4 abriu no terminal integrado e mostrou a própria tela de login. A seta para baixo mudou a opção marcada, então o teclado chega ao processo.
5. **Sessão do Claude.** O Claude Code 2.1.346 abriu numa segunda aba e mostrou a tela inicial de escolha de tema.
6. **Troca de abas.** Voltar para a aba do Codex redesenhou a tela como estava, com a opção 2 marcada.
7. **Tema escuro.** Formulário e prévia corretos no tema escuro.

## Defeito achado só no app real e corrigido

Com `freezePrototype` ligado, a janela abria em branco: `TypeError: Attempted to assign to readonly property` no código do xterm.js. Os testes no navegador passavam porque o congelamento só existe dentro do Tauri. A opção foi desligada (D-16) e o xterm.js passou a carregar só quando uma sessão abre, o que também reduziu o JavaScript da abertura de 630 kB para 296 kB.

## Testes novos desta fase

- `core/tests/agents.rs` (11): argumentos do Codex e do Claude para cada tipo de início, modo, modelo, esforço e mensagem; recusa de valores que a CLI instalada não lista; recusa de esforço de versões antigas; pasta inexistente; comandos oficiais de login; capacidades lidas do `--help` e do catálogo; catálogo ilegível informado, não adivinhado; `.cmd` recusa metacaracteres e `.exe` não.
- `core/src/agents/auth.rs` (7): saídas reais de "deslogado" das duas CLIs; Codex logado com ChatGPT; linha de chave de API do Codex nunca repassada à interface; respostas desconhecidas.
- `src/terminal/mod.rs` (2): decodificação UTF-8 em pedaços.
- `features/terminal/options.test.ts` e `sessions.test.ts`: modelos e esforços oferecidos, Planejar só quando a CLI tem o modo, prévia do comando, histórico da sessão repassado a quem se inscreve depois.
- `features/dashboard/Overview.test.tsx` (+2): login mostrado como a CLI informou; falha na verificação não vira "conectado" nem "desconectado".

## Não verificado nesta fase

- macOS e Windows: o CI das três plataformas roda quando a branch for enviada ao GitHub.
- Estado "logado": exige a conta do dono do projeto, no Mac dele.
- Abrir no terminal do sistema: fica para a Fase 8.
