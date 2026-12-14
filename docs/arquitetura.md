# Arquitetura do AI Assistant Workspace (v2)

Nome do produto: **AI Assistant Workspace**, subtítulo "for Codex CLI & Claude Code". Este documento descreve a arquitetura alvo. As decisões e seus motivos estão em `docs/decisoes.md`. O que vem de cada ferramenta externa, com a fonte, está em `docs/integracoes.md`.

## 1. Princípios

1. **Local-first.** Nenhum arquivo de projeto sai da máquina. Sem telemetria. Sem API key própria. O app nunca lê nem guarda tokens dos agentes.
2. **A ferramenta oficial decide.** Instalar, ativar e verificar RTK, TokenEconomizer, Codex e Claude Code é sempre feito pelos comandos oficiais de cada um. O app orquestra, mostra e confirma; não reimplementa.
3. **Nada fixo que a CLI possa informar.** Modelos, níveis de esforço e modos de permissão são lidos da CLI instalada e guardados em cache por versão.
4. **Toda alteração de configuração segue o mesmo fluxo:** prévia → backup → autorização explícita → aplicação → verificação pelo comando oficial → registro. Qualquer passo que falha interrompe o fluxo e deixa o backup disponível.
5. **Falha de plugin não bloqueia agente.** RTK e TokenEconomizer são opcionais. Um erro neles aparece no diagnóstico e nunca impede abrir uma sessão.
6. **Regra de negócio só no Rust.** A interface React mostra estado e envia intenções. Ela não decide caminho, não monta comando e não interpreta saída de CLI.

## 2. Visão geral

```mermaid
flowchart TB
  subgraph UI["apps/desktop/src (React + TypeScript)"]
    Pages["Páginas: Visão geral · Projetos · Terminal · Worktrees · Integrações · Biblioteca · Diagnóstico · Configurações"]
    IPC["lib/ipc.ts (chamadas tipadas)"]
    Pages --> IPC
  end
  subgraph Shell["apps/desktop/src-tauri (crate do app)"]
    Cmds["commands/* (camada fina)"]
    PTY["terminal (portable-pty)"]
  end
  subgraph Core["apps/desktop/src-tauri/core (crate aiw_core, sem Tauri)"]
    Proc["process: execução segura"]
    Fs["fsx: escrita atômica, backup, restauração"]
    Agents["agents: Codex, Claude"]
    Integr["integrations: RTK, TokenEconomizer"]
    Proj["projects: registro, contexto, checkpoints, biblioteca"]
    Git["git: status, diff, worktrees"]
    Mig["migration: importação da v1"]
    Diag["diagnostics"]
  end
  IPC -- invoke --> Cmds
  Cmds --> Core
  Cmds --> PTY
  Agents --> Proc
  Integr --> Proc
  Git --> Proc
  Integr --> Fs
  Proj --> Fs
  Mig --> Fs
```

O crate `aiw_core` não depende do Tauri nem de WebView. Ele compila e é testado com `cargo test` em macOS, Windows e Linux, inclusive no CI sem interface gráfica. O crate do app só registra comandos, gerencia o PTY e a janela.

## 3. Estrutura de pastas

```text
apps/desktop/
├── package.json, vite.config.ts, tsconfig.json, index.html
├── src/
│   ├── main.tsx, App.tsx
│   ├── app/            navegação, provedores, atalhos de teclado
│   ├── components/     componentes de interface (botão, badge de status, painel, tabela, diálogo de confirmação)
│   ├── features/
│   │   ├── dashboard/      Visão geral
│   │   ├── projects/       Projetos, perfis, contexto, checkpoints
│   │   ├── terminal/       xterm.js
│   │   ├── worktrees/      Git e sessões isoladas
│   │   ├── integrations/   RTK, TokenEconomizer, perfis de custo
│   │   ├── library/        Biblioteca de pedidos
│   │   ├── diagnostics/
│   │   └── settings/
│   ├── i18n/           pt-BR.json, en.json, es.json
│   ├── lib/            ipc.ts (tipos espelhados do Rust), formatação
│   └── styles/         tokens de tema claro e escuro (Tailwind)
└── src-tauri/
    ├── Cargo.toml (workspace), tauri.conf.json, capabilities/
    ├── src/            main.rs, lib.rs, commands/, terminal/
    └── core/           crate aiw_core
        └── src/
            ├── process/       execução com lista de argumentos, timeout, ambiente controlado
            ├── fsx/           escrita atômica, backups, restauração
            ├── agents/        trait AgentAdapter, codex.rs, claude.rs, leitura de capacidades
            ├── integrations/  rtk.rs, tokeneconomizer.rs, cost_profile.rs
            ├── projects/      registro, contexto (AGENTS.md, CLAUDE.md), checkpoints, biblioteca
            ├── git/           status, diff, branches, worktrees
            ├── migration/     leitura dos três armazenamentos da v1
            ├── diagnostics/
            └── changeplan.rs  fluxo prévia → backup → autorização → aplicar → verificar
docs/
├── auditoria-v1.md, arquitetura.md, decisoes.md, matriz-funcionalidades.md
├── seguranca.md, integracoes.md
├── instalacao.md (Fase 10), migracao.md (Fase 9)
└── evidencias/   saídas reais de CLIs e testes usadas como prova
```

A `rewrite/v2` começou do zero, sem histórico e sem arquivos da v1 (D-15). A v1 continua na `main` e na branch local `backup/v1-pre-v2` até a Fase 10.

## 4. Módulos do backend

### 4.1 `process`: execução segura

- Recebe `program` e `args: Vec<OsString>`. Nunca recebe uma linha de comando em texto. Não existe função que passe texto para `sh -c` ou `cmd /c`.
- Resolve o executável no `PATH` uma vez e guarda o caminho absoluto usado, que aparece no diagnóstico.
- Timeout obrigatório em chamadas de leitura (versão, status, help). Processos longos (instalação) são cancelados pelo usuário.
- Ambiente: herda o do usuário (as CLIs precisam do `PATH` e da autenticação delas), mas remove variáveis do próprio app e nunca registra no log valores de variáveis.
- Windows: os shims `.cmd` do npm são executados pela `std::process::Command` do Rust, que desde a 1.77.2 escapa argumentos de arquivos em lote ou recusa a chamada quando não consegue escapar com segurança (correção do CVE-2024-24576). Quando existir o `.exe` nativo ou o `node` com o script do pacote, ele tem preferência, como na v1.
- Saída capturada com limite de tamanho e decodificação UTF-8 com substituição.

### 4.2 `agents`: Codex e Claude Code

Uma trait `AgentAdapter` com as mesmas operações para os dois agentes:

| Operação | Codex (0.177.4) | Claude Code (2.1.346) |
|---|---|---|
| Detectar e versão | `codex --version` | `claude --version` |
| Autenticação | `codex login status` (código de saída e texto) | `claude auth status --json` (`loggedIn`, `authMethod`) |
| Diagnóstico | `codex doctor --json` | `claude doctor` |
| Capacidades | `codex --help`, `codex debug models` (JSON por modelo, com níveis de esforço) | `claude --help` (escolhas de `--permission-mode`, níveis de `--effort`, aliases de `--model`) |
| Nova sessão | `codex --cd DIR [--model M] [-s MODO] [-a on-request]` | `claude [--model M] [--effort E] [--permission-mode P]`, com diretório de trabalho = projeto |
| Continuar última | `codex resume --last` | `claude --continue` |
| Histórico | `codex resume` (seletor) | `claude --resume` (seletor) |
| Plugins | `codex plugin marketplace add`, `codex plugin add/remove/list` | `claude plugin marketplace add/remove/list`, `claude plugin install/uninstall/list --json` |

Regras:

- O app só oferece um valor que apareceu nas capacidades lidas da versão instalada. Se a leitura falhar, o campo vira texto livre validado (`[A-Za-z0-9_.:/\[\]-]`), com o aviso de que não foi possível confirmar.
- O cache de capacidades é invalidado quando a versão muda.
- Os padrões de segurança da v1 continuam: Codex com `--ask-for-approval on-request` e `--sandbox workspace-write` (ou `read-only` no Planejar); Claude no modo de permissão padrão da CLI (sem flag) ou `plan` no Planejar. Modos que desligam aprovações (`danger-full-access`, `--dangerously-*`, `bypassPermissions`) não aparecem na interface.
- Arquivos de autenticação (`~/.codex/auth.json`, credenciais do Claude) nunca são lidos, copiados, incluídos em backup de projeto nem migrados.

### 4.3 `integrations`

Detalhes em `docs/integracoes.md`. Resumo:

- **RTK:** instalar pelo instalador oficial ou Homebrew; versão por `rtk --version`; ativação por agente com `rtk init -g` / `rtk init -g --codex`, sempre precedida de `--dry-run`, backup e autorização; verificação por `rtk init --show` / `rtk init --codex --show` (nunca por busca de texto no arquivo); economia por `rtk gain --all --format json`.
- **TokenEconomizer:** clone oficial num diretório estável de dados do app; marketplace e plugin registrados separadamente em cada agente com os comandos oficiais; estado por `te doctor` e `te --host claude|codex status --json`; configuração por `te config set … [--global]`.
- **Perfis de custo:** Econômica, Equilibrada e Completa, traduzidos em chaves oficiais do `te config`. Cada perfil mostra antes quais recursos fazem chamadas de modelo.
- As variáveis `TOKEN_OPTIMIZER_*` da v1 pertencem a outro plugin e não são usadas pela integração com o TokenEconomizer (ver auditoria, I1).

### 4.4 `changeplan`: alterações de configuração

```mermaid
sequenceDiagram
  participant U as Usuário
  participant UI as Interface
  participant C as aiw_core
  participant T as CLI oficial
  UI->>C: planejar(ação)
  C->>T: prévia (--dry-run, quando existe)
  C->>C: listar arquivos afetados e guardar o conteúdo
  C-->>UI: plano (comando exato, arquivos, prévia, custos)
  U->>UI: autoriza
  UI->>C: aplicar(plano, autorização)
  C->>C: comparar o conteúdo (nada mudou desde a prévia)
  C->>C: backup com manifesto
  C->>T: comando oficial
  C->>T: verificação oficial (--show, status, doctor)
  C-->>UI: resultado verificado ou falha com backup disponível
```

O backup fica em `<dados do app>/backups/<data UTC>-<ação>/` com um `manifest.json` (caminho original, se existia, tamanho, permissões, comando oficial que rodou) e as cópias em `files/`. A comparação "nada mudou desde a prévia" é feita byte a byte com o conteúdo guardado na prévia, sem precisar de biblioteca de hash. A restauração cria antes um backup do estado atual (a restauração também pode ser desfeita), devolve cada arquivo de forma atômica com a permissão original e remove os arquivos que a alteração criou. Implementado em `core/src/backup.rs`; o RTK usa em `core/src/integrations/rtk.rs`.

### 4.5 `projects`

- Registro de projetos (caminho, favorito, último acesso, perfil por agente) num único `state.json` com versão de esquema, gravado de forma atômica (arquivo temporário no mesmo diretório, `fsync`, `rename`).
- Contexto compartilhado: abre projetos da v1 com os nomes de pasta deles nos três idiomas, `AGENTS.md`, `CLAUDE.md`, instruções do projeto e o arquivo de andamento.
- Registro compartilhado entre agentes: o arquivo de andamento continua em Markdown (os dois agentes leem nativamente). Cada checkpoint tem seções fixas: feito, decisões, testes, problemas pendentes, próximo passo, agente e data.
- Biblioteca de pedidos: arquivo de dados próprio da v2 nos três idiomas, com favoritos e pedidos do próprio usuário no armazenamento do app.

### 4.6 `git`

Status, diff, branches e worktrees pelo `git` instalado, com argumentos separados. Regras herdadas da v1: nunca `--force`, nunca remover worktree com alterações, nunca apagar branch, nunca mesclar. Duas sessões simultâneas (Codex e Claude) rodam em worktrees diferentes; a comparação entre elas é só leitura (`git diff A...B`).

### 4.7 `terminal`

PTY por `portable-pty` e xterm.js na interface. Cada sessão tem um id, o diretório e o comando exato que foi aberto. Se o PTY falhar numa plataforma, a opção "Abrir no terminal do sistema" continua disponível (comportamento da v1). O PTY só vira padrão quando passar nos testes das três plataformas no CI.

## 5. Interface

Navegação da barra lateral, seguindo a referência enviada: **Visão geral**, **Projetos**, **Terminal**, **Worktrees**, **Integrações**, **Biblioteca**, **Diagnóstico**, **Configurações**.

- Visão geral: um cartão por componente (Codex, Claude, RTK, TokenEconomizer) com versão instalada, estado verificado e data da verificação; projetos recentes; sessões recentes; atualizações disponíveis; atalhos.
- Métricas do RTK e do TokenEconomizer aparecem em blocos separados, com a fonte (`rtk gain`, `te status`) e o rótulo "estimativa informada pela ferramenta". Nenhum valor aparece como economia financeira comprovada.
- Todo estado mostrado vem de uma verificação real, com horário. Sem verificação, o cartão diz "não verificado", nunca um valor padrão.
- Tema claro e escuro, `Ctrl/⌘+K` para a paleta de ações, foco visível, rótulos acessíveis, `prefers-reduced-motion` respeitado.
- Idiomas: pt-BR, inglês e espanhol, com teste de paridade de chaves.

## 6. Dados do app

| Item | Local |
|---|---|
| Estado (`state.json`) | macOS `~/Library/Application Support/AI Assistant Workspace`, Linux `$XDG_DATA_HOME/ai-assistant-workspace`, Windows `%APPDATA%\AI Assistant Workspace` |
| Clone do TokenEconomizer | `<dados>/integrations/TokenEconomizer` |
| Backups de configuração | `<dados>/backups/` |
| Cache de capacidades das CLIs | `<dados>/cache/` |
| Registro de operações | `<dados>/logs/operations.jsonl`, sem conteúdo de arquivos e sem valores de variáveis |

## 7. Testes

- `cargo test` no `aiw_core` com CLIs simuladas (scripts falsos `codex`, `claude`, `rtk`, `te`, `git` num `PATH` temporário) e `HOME` temporário. Nenhum teste toca a configuração real.
- Testes de caminhos com espaços, acentos, aspas e caracteres especiais em todas as operações de arquivo e processo.
- `vitest` para a interface (componentes, i18n, paridade de chaves).
- GitHub Actions em `macos-latest`, `windows-latest` e `ubuntu-latest`: `cargo test`, `cargo clippy`, `npm test`, `tauri build` sem assinatura.
- Os testes da v1 continuam rodando enquanto os arquivos da v1 existirem.
