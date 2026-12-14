# Evidências: terminais, aparência e contas

Data: 13/12/2026. Ambiente: Linux x86_64 (Ubuntu 24.04), Rust 1.97.0, Node.js 22, WebKitGTK 2.52.6, Xvfb 1280×820. Claude Code 2.1.346 e Codex 0.177.4 reais, sem login (a rede deste ambiente bloqueia os servidores de login). O app rodou com uma pasta pessoal temporária (`HOME=/root/aiw-home-acc`) e uma pasta de dados própria; nenhuma configuração real foi usada.

## App real

1. **Aparência.** Português, tema Preto e destaque azul aplicados (`fase5-tema-preto.png`). Os 8 temas do terminal aparecem com amostra; "Meia-noite" foi aplicado aos terminais já abertos (`fase5-temas-terminal.png`).
2. **Contas.** Conta "Empresa B" criada com as pastas sugeridas `~/.claude-empresa-b` e `~/.codex-empresa-b`; `accounts.json` gravado só com nome, cor e pastas; pastas com permissão `0700` (`fase5-contas.png`, `fase5-nova-conta.png`).
3. **Entrar.** O diálogo mostra a forma de entrar e o comando antes de rodar: `CLAUDE_CONFIG_DIR=… claude auth login` (`fase5-login-conta.png`) e `CODEX_HOME=… codex login --device-auth` (`fase5-login-metodos.png`). Rodando: o Claude abriu o fluxo oficial (a imagem com a URL de login não foi guardada); o Codex respondeu `Error logging in: error sending request for url (https://auth.openai.com/api/accounts/deviceauth/usercode)` por causa da rede daqui, e o app leu "Não conectado" depois.
4. **Sessões ao mesmo tempo.** Claude como "Empresa B" em "Site Empresa B", Codex e Claude como "Padrão" em "Projeto Demo". `/proc/<pid>/environ` e `cwd` de cada processo:

   | Sessão | Pasta | Variável |
   |---|---|---|
   | Claude · Empresa B | `Site Empresa B` | `CLAUDE_CONFIG_DIR=/root/aiw-home-acc/.claude-empresa-b` |
   | Codex · Padrão | `Projeto Demo` | nenhuma (usa `~/.codex`) |
   | Claude · Padrão | `Projeto Demo` | nenhuma (usa `~/.claude`) |

   Numa segunda rodada, o Codex como "Empresa B" recebeu `CODEX_HOME=/root/aiw-home-acc/.codex-empresa-b` e gravou os próprios arquivos (`config.toml`, `logs_2.sqlite`) só nessa pasta. Ao fechar o app, todos os processos dos agentes terminaram junto.
5. **Layouts.** Abas, lado a lado e grade com 3 sessões (`fase5-grade-3-sessoes.png`, `fase5-terminais-lado.png`). Abas com largura igual que encolhem; numa aba estreita a etiqueta da conta vira só o ponto colorido.
6. **Filtro.** Por agente ("Codex") e por conta ("Empresa B"): "1 de 2", e a outra sessão continuou rodando.
7. **Modo foco e barra lateral.** Ctrl+Shift+F com o terminal em foco deixou só os terminais (`fase5-modo-foco.png`); Ctrl+Shift+S escondeu a barra lateral. As preferências voltaram iguais depois de reabrir o app; sem nenhuma sessão, o formulário aparece mesmo se estava escondido.
8. **Terminal do sistema.** "Abrir no XTerm" como "Empresa B": `xterm -e /usr/bin/env CLAUDE_CONFIG_DIR=/root/aiw-home-acc/.claude-empresa-b /opt/node22/bin/claude`, e o Claude dentro do XTerm rodou em `Site Empresa B` com a variável da conta.

## Ajustes feitos durante o teste

- "Todas" no filtro de projeto e de agente: o português, o espanhol, o francês e o italiano precisam de gênero; agora há um rótulo por campo ("Todos" para agente e projeto, "Todas" para conta).
- Abas cortadas sem aviso quando havia muitas: passaram a ter largura igual e título com reticências, com o nome completo ao passar o mouse.
- Nomes de tema cortados ("Igual ao a…"): agora quebram em duas linhas.
- Com o formulário escondido e nenhuma sessão, a tela não tinha como começar: o formulário aparece enquanto não há sessão.
- O login por conta não tinha as formas de entrar da v1: entraram Console e SSO (Claude) e código de dispositivo (Codex), com o aviso do Console.

## Verificações

| Verificação | Comando (em `apps/desktop`) | Resultado |
|---|---|---|
| Tipos da interface | `npm run typecheck` | sem erros |
| Testes da interface | `npm test` | 14 arquivos, 87 testes, todos passaram |
| Formatação Rust | `cargo fmt --all --check` (em `src-tauri`) | sem diferenças |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` | sem avisos |
| Testes Rust | `cargo test --workspace --locked` | 88 testes, todos passaram |
| App compilado | `npx tauri build --debug --no-bundle` | binário gerado |

## Falta conferir no Mac

Terminal da Apple com perfil e o pedido de autorização de automação; login completo do Claude e do Codex por conta; item das Chaves separado por `CLAUDE_CONFIG_DIR`; atalhos com ⌘.
