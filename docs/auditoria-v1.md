# Fase 1: auditoria da versão 1

Data: 13/12/2026. Versão auditada: `main` em `503c0b2` ("Release Professional build 3 under version 1.0"). Os arquivos citados com caminho e linha estão nesse commit, que também fica na branch local `backup/v1-pre-v2` até a Fase 10.

Por decisão do dono do projeto (13/12/2026), a `rewrite/v2` começou do zero, sem o histórico e sem nenhum arquivo da v1 (`decisoes.md`, D-15).

Este documento registra o que existe na versão 1, o que foi verificado e o que precisa mudar. Ele complementa `AUDITORIA-1.0-PROFESSIONAL.md` (27/11/2026), que já corrigiu os problemas de segurança de backup, Windows e CI. Os itens daquela auditoria não são repetidos aqui, a não ser quando continuam abertos.

## 1. Estado do Git antes de qualquer alteração

| Verificação | Resultado |
|---|---|
| `git status` em `main` | limpo, sem alterações locais |
| Branches remotas | só `main` |
| Tags | `1.0`, `v1.0`, `v1.0.1` |
| Commits em `main` | 29 |
| Arquivos versionados | 97 |

## 2. Linha de base dos testes (executada neste ambiente, Linux x86_64)

| Comando | Resultado |
|---|---|
| `/bin/bash ASSISTENTE-IA-MAC.command --check` | saída 0 |
| `python3 -I -m unittest discover -s tests -p 'test_*.py'` | 395 testes, OK, 12 ignorados (sem Tk, sem macOS, sem Windows) |
| `/bin/bash tests/test_rtk.sh` | 158 PASS, 0 FAIL |
| App SwiftUI do macOS | **não compilado** (exige macOS) |

## 3. Fontes oficiais consultadas nesta auditoria

Nada nesta seção vem de memória. Cada item foi lido no repositório ou executado.

| Fonte | Versão lida | Como |
|---|---|---|
| `rtk-ai/rtk` | `develop` (branch padrão) em `771733e` (10/12/2026), `Cargo.toml` 0.49.0. Correção feita na fase 5: a última versão publicada é a `v1.3.0` (`master`, `b3693b4`, 30/11/2026), com as mesmas saídas de `rtk init` | clone, `README.md`, `src/lib.rs` (definição de `rtk init`) |
| `microsoft/TokenEconomizer` | `main` em `7993da5` (30/11/2026) | clone, `README.md`, `plugin/README.md`, `tokeneconomizer/plugin/cli.py` |
| OpenAI Codex CLI | `codex-cli 0.177.4` (npm `@openai/codex`) | instalado num diretório temporário, `--help` de cada subcomando e `codex debug models` |
| Claude Code | `2.1.346` (npm `@anthropic-ai/claude-code`) | instalado num diretório temporário, `--help` de cada subcomando e `claude auth status --json` |

As saídas estão em `docs/evidencias/cli-2026-12-13/`. As CLIs rodaram com um `HOME` temporário e vazio: nenhuma configuração real foi lida ou alterada.

## 4. Inventário da versão 1

| Camada | Arquivos | Linhas | Papel |
|---|---|---|---|
| Launcher de terminal (Bash 3.2) | `ASSISTENTE-IA-MAC.command`, `lib/*.sh` | ≈ 5.200 | Menus de terminal no macOS e no Linux, e a ponte `--app` usada pelo app do Mac |
| Painel Linux/Windows (Python + Tkinter) | `desktop/*.py`, `desktop/workflows.json` | ≈ 3.250 | Painel gráfico portátil |
| App macOS (SwiftUI + AppKit) | `macOS/*.swift`, `*.lproj` | ≈ 2.860 | App nativo que chama o launcher Bash e abre o Terminal.app |
| Launcher Windows (PowerShell) | `ASSISTENTE-IA-WINDOWS.ps1`, `.cmd` | ≈ 350 | Menu de terminal no Windows |
| Contratos compartilhados | `lib/*.tsv`, `lib/*.txt` | ≈ 130 | Biblioteca de pedidos, exclusões de backup, padrões de segredos, layouts de pasta |
| Testes | `tests/*` | ≈ 5.000 | Python `unittest` e um script Bash para RTK |

Arquivos maiores: `ASSISTENTE-IA-MAC.command` (1.629 linhas), `desktop/panel.py` (1.295), `lib/projects.sh` (1.103).

## 5. Matriz do que a versão 1 faz

Legenda de plataforma: **M** app macOS, **P** painel Python (Linux e Windows), **T** menu de terminal.

| Área | Funcionalidade | Onde existe | Observação |
|---|---|---|---|
| Projetos | Criar projeto (estrutura mínima ou organizada) com layout por idioma e agrupamento por agente | M P T | `lib/project-layouts.tsv` |
| Projetos | Abrir existente, recentes (até 20), pasta padrão | M P T | |
| Projetos | Organizar projeto existente: cria a estrutura e guarda os originais em `DOCS/LEGADO/organizacao-*` | T | `lib/projects.sh:482` |
| Projetos | Favoritos e busca | M P | Armazenados em lugares diferentes no Mac e no painel |
| Projetos | Perfil por projeto (agente, modelo, esforço, permissão) | M P T | Listas de esforço fixas no código |
| Contexto | `AGENTS.md`, `CLAUDE.md`, `INSTRUCOES/PROJETO.md`, `DOCS/ANDAMENTO.md` | M P T | Instruções compartilhadas entre os agentes |
| Contexto | Auditoria do contexto (tamanho, segredos, imports, duplicatas) | P T (M pela ponte) | Estimativa bytes ÷ 4 |
| Contexto | Compactar checkpoints antigos | P T | |
| Agentes | Nova sessão, retomar a última, escolher do histórico | M P T | Abre o terminal do sistema |
| Agentes | Modo Planejar (somente leitura) | M P T | Codex `--sandbox read-only`, Claude `--permission-mode plan` |
| Agentes | Checkpoint ao trocar de agente e revisão pelo outro agente | M P | Grava em `DOCS/ANDAMENTO.md` |
| Agentes | Verificar login e versões | M P T | `codex login status`, `claude auth status` |
| Biblioteca | 21 pedidos em 3 idiomas | P T (M pela ponte) | `lib/prompt-library.tsv` |
| Git | Status, sessões isoladas em worktree, gerenciar e remover worktree limpo, limpar registros | M P | Nunca usa `--force` |
| Verificações | Comandos de teste e build por projeto, detecção por manifesto | M P | |
| Backup | ZIP seguro com prévia, restauração em pasta nova | M P T | 52 regras de exclusão |
| RTK | Instalar (instalador oficial com SHA-256 ou Homebrew), atualizar, ativar e desativar por agente, `rtk gain` | M T | Prévia `--dry-run` antes de aplicar |
| "Token Optimizer" | Ativar e desativar, atualizar, evitar compressão dupla com RTK | M (P só detecta) | É outro plugin, ver I1 |
| Statusline | Statusline do Claude com uso de contexto | T | `lib/statusline*.sh` |
| Atualizações | Mac instala atualização verificada; Linux e Windows avisam | M P | SHA-256 e `codesign --verify`; assinatura ad hoc |
| Idiomas | pt-BR, inglês, espanhol | M P (T em pt/en) | |
| CI | Testes em Linux, macOS e Windows; rascunho de release por tag | GitHub Actions | |

## 6. Problemas encontrados

Severidade: **Alta** quebra uma função ou engana o usuário; **Média** limita ou fragiliza; **Baixa** manutenção.

### 6.1 Integrações (comparadas com as versões atuais das ferramentas)

| ID | Sev. | Onde | Problema | Evidência |
|---|---|---|---|---|
| I1 | Alta | `lib/app.sh:73,98,101`, `desktop/core.py:514`, `desktop/workflows.py:15`, `macOS/Settings.swift`, `macOS/Workflows.swift` | O "Token Optimizer" da v1 é o plugin `token-optimizer@alexgreensh-token-optimizer`, de outro autor. **Não é o Microsoft TokenEconomizer.** As variáveis `TOKEN_OPTIMIZER_BASH_COMPRESS` e `TOKEN_OPTIMIZER_NO_UPDATED_TOOL_OUTPUT` pertencem a esse plugin. A v1 não tem nenhuma integração com o TokenEconomizer. | `APP_OPTIMIZER_MARKET='alexgreensh-token-optimizer'` em `lib/app.sh:101` |
| I2 | Alta | `ASSISTENTE-IA-MAC.command:430`, `macOS/Backend.swift` | O esforço `ultracode` é aceito para o Claude Code, mas o `--help` do Claude Code 2.1.346 lista só `low, medium, high, xhigh, max`. | `evidencias/.../claude.txt`, linha do `--effort` |
| I3 | Alta | `ASSISTENTE-IA-MAC.command:710` | A v1 abre o Claude com `--permission-mode default`. O `--help` do 2.1.346 lista `acceptEdits, auto, bypassPermissions, manual, dontAsk, plan`; `default` não aparece. Não foi possível abrir uma sessão real aqui para confirmar se o valor é recusado (as CLIs não têm login neste ambiente). | `evidencias/.../claude.txt`, linha do `--permission-mode` |
| I4 | Média | `ASSISTENTE-IA-MAC.command:706` | O esforço do Codex é enviado com `-c model_reasoning_effort=…`. No Codex 0.177.4, `-c` está marcado como **Deprecated**, e não existe flag própria de esforço no `--help`. | `evidencias/.../codex.txt` |
| I5 | Média | `ASSISTENTE-IA-MAC.command:429` | Os níveis do Codex são fixos (`low … ultra`). O catálogo real (`codex debug models`) varia por modelo: `gpt-6-luna` e `gpt-5.6-luna` não têm `ultra`, `gpt-5.5` para em `xhigh`, e `gpt-6.3-astra` tem `persistent`, que a v1 não conhece. | `evidencias/.../codex-debug-models-resumo.json` |
| I6 | Média | Modelos | A v1 não oferece lista de modelos: o usuário digita o nome. O Codex tem catálogo em JSON (`codex debug models`, campo `visibility`). O Claude Code documenta aliases (`fable`, `opus`, `sonnet`) e nome completo no `--help`, sem comando de catálogo. | `evidencias/.../claude.txt`, linha do `--model` |
| I7 | Média | `lib/rtk.sh:475-481` | O RTK é dado como ativo quando o texto `rtk hook codex` ou `rtk hook claude` aparece no arquivo de configuração. O pedido para a v2 exige confirmar com `rtk init --show` / `rtk init --codex --show`. A v1 só usa `--show` depois de ativar. | código citado |
| I8 | Média | `lib/rtk.sh:522-583` | Ativar ou desativar o RTK mostra a prévia `--dry-run` e pede confirmação, mas **não faz backup** de `~/.claude/settings.json` nem de `~/.codex/hooks.json` antes do `rtk init`. | código citado |
| I9 | Média | `rtk init` | O `rtk init -g` pode fazer perguntas (patches opcionais, proxy `rtk-proxy`, filtros personalizados). A v1 roda no terminal e o usuário responde. Na v2, as perguntas precisam de terminal (PTY) ou de flags explícitas (`--no-patch`, `--no-trust-filters`), escolhidas pelo usuário. | `rtk-0.49.0-init-flags.rs.txt` |
| I10 | Média | TokenEconomizer | O TokenEconomizer documenta como testados Claude Code 2.1.300 a 2.1.329 e Codex 0.153.1 a 0.171.0. As versões atuais no npm são 2.1.346 e 0.177.4, **acima** do que foi testado. A v2 precisa avisar "versão não testada pelo TokenEconomizer" sem bloquear. | `README.md` do TokenEconomizer, "Supported versions" |
| I11 | Baixa | RTK + TokenEconomizer | O TokenEconomizer registra uma interação conhecida: com rtk 0.45.0, `rtk pytest` não imprime nada quando o pytest falta, e o plugin não aprende o fato correspondente. Não exige correção, mas o diagnóstico deve citar. | `plugin/README.md`, "Using with rtk" |
| I12 | Baixa | Login | `codex login status` existe no 0.177.4 (a auditoria anterior tinha dúvida). O Claude 2.1.346 tem `claude auth status --json` com `loggedIn` e `authMethod`; a v1 lê o texto. | `evidencias/.../codex-login.txt`, `claude-auth-status.txt` |

Recursos novos das CLIs que a v1 não usa e que a v2 pode aproveitar, sem inventar opções:

- Codex: `codex doctor --json` (relatório redigido), `codex resume --last`, `codex fork`, `--worktree`, `codex plugin marketplace add|list|upgrade|remove`, `codex plugin add|list|remove`.
- Claude Code: `claude doctor`, `claude auth status --json`, `claude plugin list --json`, `claude plugin marketplace add|list|remove|update`, `--worktree`, `--name`, `--session-id`.

### 6.2 Arquitetura e manutenção

| ID | Sev. | Problema |
|---|---|---|
| A1 | Alta | A mesma regra de negócio existe em até quatro linguagens (Bash, Python, Swift, PowerShell). A consistência depende de testes de paridade. Cada recurso novo custa quatro implementações. |
| A2 | Média | O app do macOS é uma casca sobre o launcher Bash: cada ação abre `/bin/bash ASSISTENTE-IA-MAC.command --app …` e lê linhas de texto. Erros chegam como texto livre. |
| A3 | Média | O terminal do agente é sempre externo (Terminal.app, xterm, cmd). O app não vê a saída nem o fim da sessão, a não ser por arquivos de status temporários. |
| A4 | Média | O estado está em três lugares: arquivos de texto em `STATE_DIR` (Bash), `desktop.json` (Python) e `UserDefaults` do domínio `dev.anglerson.assistente-ia` (Swift). Favoritos do Mac ficam em `pinnedProjects`, os do painel em `desktop.json → favorites`. A migração precisa ler os três. |
| A5 | Baixa | Arquivos grandes demais para revisar com segurança: `ASSISTENTE-IA-MAC.command` (1.629 linhas), `panel.py` (1.295), `projects.sh` (1.103). |
| A6 | Baixa | O app do Mac monta um script `.command` com valores entre aspas simples (`shellQuote`). A citação está correta, mas é montagem de string de shell; a v2 deve chamar processos com lista de argumentos. |

### 6.3 Segurança (itens ainda abertos)

| ID | Sev. | Problema |
|---|---|---|
| S-A | Média | App do Mac com assinatura ad hoc e sem notarização. A atualização verifica integridade (SHA-256), não autenticidade. |
| S-B | Média | Alterações em configuração global dos agentes (RTK, plugins) sem backup prévio (ver I8). |
| S-C | Baixa | A detecção de segredos usa 7 padrões. |

Itens de segurança já corrigidos na build 3 e que a v2 precisa manter: exclusões de backup, abertura de arquivos sem seguir links (`O_NOFOLLOW`), restauração só em pasta nova com validação de caminho, nenhum modo que desliga sandbox ou aprovações, argumentos sem passar pelo `cmd.exe` no Windows.

## 7. O que a v2 precisa manter compatível

Nenhum arquivo da v1 é copiado. Estes pontos são requisitos de compatibilidade, escritos de novo na v2:

1. Abrir projetos criados pela v1: nomes de pasta nos três idiomas, `AGENTS.md`, `CLAUDE.md`, instruções e andamento.
2. Ler e continuar checkpoints em `DOCS/ANDAMENTO.md` / `DOCS/PROGRESS.md` / `DOCUMENTOS/PROGRESO.md`.
3. Biblioteca de pedidos, regras de backup e padrões de segredos reescritos, cobrindo pelo menos as mesmas categorias da v1 (21 pedidos, 52 regras de exclusão, 7 padrões).
4. Padrões seguros: Codex com `--ask-for-approval on-request` e `--sandbox workspace-write` (ou `read-only` no Planejar); nada que desligue aprovações sem pedido explícito.
5. Worktrees: nunca `--force`, remoção só de worktree limpo, branch preservada.

## 8. Conclusão

A v1 funciona e está bem testada nas partes em Bash e Python, mas a lógica repetida em quatro linguagens e o terminal externo limitam a evolução. Três pontos da integração com os agentes estão desatualizados em relação às CLIs atuais (I2, I3, I4), e a integração chamada "Token Optimizer" não é o TokenEconomizer da Microsoft (I1). A arquitetura proposta para a v2 está em `docs/arquitetura.md`, e a matriz de funcionalidades em `docs/matriz-funcionalidades.md`.
