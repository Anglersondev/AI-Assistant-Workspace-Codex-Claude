# Integrações: o que cada ferramenta oficial oferece

Este documento lista só o que foi lido nas fontes oficiais ou executado. Cada linha diz de onde veio. Quando uma ferramenta muda, este arquivo é atualizado antes do código.

Data da última leitura: 13/12/2026.

| Ferramenta | Versão lida | Fonte |
|---|---|---|
| OpenAI Codex CLI | 0.177.4 | `npm @openai/codex`, `--help` executado (`evidencias/cli-2026-12-13/codex*.txt`) |
| Claude Code | 2.1.346 | `npm @anthropic-ai/claude-code`, `--help` executado (`evidencias/cli-2026-12-13/claude*.txt`) |
| RTK | release `v1.3.0` (`master` `b3693b4`, 30/11/2026); `develop` `771733e` (Cargo 0.49.0) conferido também | `github.com/rtk-ai/rtk`: `README.md`, `INSTALL.md`, `docs/guide/getting-started/installation.md`, `install.sh`, `src/lib.rs`; binários compilados das duas versões |
| TokenEconomizer | `main` `7993da5` | `github.com/microsoft/TokenEconomizer`: `README.md`, `plugin/README.md`, `tokeneconomizer/plugin/cli.py` |

## 1. OpenAI Codex CLI

| Necessidade | Comando oficial | Observação |
|---|---|---|
| Versão | `codex --version` | imprime `codex-cli 0.177.4` |
| Login | `codex login status` | subcomando listado em `codex login --help` |
| Diagnóstico | `codex doctor --json` | "Emit a redacted machine-readable report" |
| Modelos e esforço | `codex debug models` | JSON com `slug`, `visibility`, `default_reasoning_level`, `supported_reasoning_levels[].effort`. Só modelos com `visibility = "list"` aparecem na interface |
| Modelo | `-m, --model <MODEL>` | |
| Sandbox | `-s, --sandbox read-only\|workspace-write\|danger-full-access` | a interface oferece só os dois primeiros |
| Aprovação | `-a, --ask-for-approval on-request\|never` | a interface usa `on-request` |
| Diretório | `-C, --cd <DIR>` | |
| Continuar | `codex resume --last` | |
| Histórico | `codex resume` (seletor), `codex resume --all` | |
| Esforço | **sem flag própria**. `-c key=value` está marcado "Deprecated" | Decisão D-04 em `decisoes.md` |
| Plugins | `codex plugin marketplace add\|list\|upgrade\|remove`, `codex plugin add\|list\|remove` | |
| Worktree gerenciado | `--worktree` | a v2 usa os worktrees próprios (ver `decisoes.md`, D-09) |

## 2. Claude Code

| Necessidade | Comando oficial | Observação |
|---|---|---|
| Versão | `claude --version` | imprime `2.1.346 (Claude Code)` |
| Login | `claude auth status --json` | campos `loggedIn`, `authMethod`, `apiProvider` |
| Diagnóstico | `claude doctor` | |
| Modelo | `--model <model>` | alias (`fable`, `opus`, `sonnet`) ou nome completo, conforme o `--help`. Não há comando de catálogo |
| Esforço | `--effort low\|medium\|high\|xhigh\|max` | lido do `--help` instalado |
| Permissão | `--permission-mode acceptEdits\|auto\|bypassPermissions\|manual\|dontAsk\|plan` | a interface oferece o padrão da CLI (sem flag), `plan` e, com aviso, `acceptEdits`. `bypassPermissions` não é oferecido |
| Continuar | `-c, --continue` | |
| Histórico | `-r, --resume [valor]` | |
| Nome da sessão | `-n, --name <name>` | |
| Plugins | `claude plugin marketplace add\|list\|remove\|update`, `claude plugin install\|uninstall\|enable\|disable\|update\|list --json` | |

## 3. RTK

Fonte: `README.md`, `INSTALL.md` e a definição de `Init` em `src/lib.rs`.

**Identidade.** Existem dois projetos chamados `rtk`. O correto responde a `rtk gain`. O app confirma com `rtk --version` **e** `rtk gain` antes de tratar o binário como RTK (`INSTALL.md`, "Name Collision Warning").

**Instalação.**

Fontes: `README.md` ("Install & forget"), `INSTALL.md` e `docs/guide/getting-started/installation.md` do RTK 1.3.0.

| Método | Instalar | Atualizar | Remover | No app |
|---|---|---|---|---|
| Homebrew (macOS e Linux) | `brew install rtk` | `brew upgrade <fórmula>` | `brew uninstall <fórmula>` | roda no terminal do app |
| winget (Windows) | `winget install rtk-ai.rtk` | `winget upgrade rtk-ai.rtk` | `winget uninstall rtk-ai.rtk` | roda no terminal do app |
| Cargo | `cargo install --git https://github.com/rtk-ai/rtk --branch master rtk` | o mesmo comando (o Cargo reinstala quando a `master` mudou e diz "already installed" quando não) | `cargo uninstall rtk` | roda no terminal do app |
| Script (macOS, Linux, WSL, Git Bash) | `curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh \| sh` (instala em `~/.local/bin` e confere o SHA-256 da release) | rodar o script de novo | apagar `~/.local/bin/rtk` | só para copiar: precisa de shell (D-06) |

- **Método instalado.** O app lê pelo caminho do binário: pasta `Cellar/<fórmula>/` do Homebrew (a fórmula vem do caminho, como `rtk` ou `rtk-oss`), `\Microsoft\WinGet\`, `$CARGO_HOME/bin` (ou `~/.cargo/bin`) e `$RTK_INSTALL_DIR` (ou `~/.local/bin`). Fora disso, "não identificado", e o app indica a página de versões.
- **Sem `--branch master`, o Cargo compila a `develop`**, a branch padrão. A `master` é a da release.
- **Edição Apache-2.0** (`RTK_EDITION=oss`, `brew install rtk-ai/tap/rtk-oss`, `cargo … --no-default-features`): o app não instala, mas atualiza e remove uma já instalada pelo Homebrew, porque a fórmula vem do caminho.
- **Remover** só fica disponível com o hook desligado no Claude Code e no Codex, para nenhum hook chamar um programa que não existe mais. O histórico (`rtk gain`) e as configurações do RTK ficam no computador.
- **Procurar atualização** roda `git ls-remote --tags --refs https://github.com/rtk-ai/rtk.git` só quando a pessoa pede. Contam apenas tags `vX.Y.Z`; as `dev-…-rc` são ignoradas. Um build da `develop` mostra 0.49.0 e aparece como desatualizado em relação à 1.3.0.
- **Resultado.** Depois do comando, o app roda de novo `rtk --version` e `rtk gain`; o código de saída sozinho não decide nada.

**Flags de `rtk init` (1.3.0, iguais no `develop`).** `-g/--global`, `--codex`, `--show`, `--dry-run` (não combina com `--show`), `--uninstall`, `--hook-only`, `--claude-md`, `--auto-patch`, `--no-patch`, `--trust-filters`, `--no-trust-filters`, `--agent <alvo>`.

| Ação | Claude Code | Codex |
|---|---|---|
| Prévia | `rtk init -g --dry-run` | `rtk init -g --codex --dry-run` |
| Ativar | `rtk init -g` | `rtk init -g --codex` |
| Verificar | `rtk init --show` | `rtk init --codex --show` |
| Desativar | `rtk init -g --uninstall` | `rtk init -g --codex --uninstall` |
| Economia | `rtk gain`, `rtk gain --history`, `rtk gain --daily`, `rtk gain --all --format json` | igual |

O app usa `rtk init --help` da versão instalada para confirmar que cada flag existe antes de usá-la (comportamento da v1, mantido).

**Perguntas do `rtk init -g`.** Num terminal, pode perguntar se aplica o patch no `settings.json`, oferecer o `rtk-proxy`, perguntar sobre filtros personalizados e pedir consentimento de telemetria. O app roda o `init` sem terminal e com as flags explícitas (D-17): nenhuma pergunta aparece e nenhuma resposta é dada no lugar do usuário.

**Telemetria do RTK.** Desligada por padrão. No RTK 1.3.0, o envio exige consentimento gravado (`consent_given = true`, `src/core/telemetry.rs`), dado por `rtk telemetry enable` ou respondendo "y" à pergunta do `rtk init` num terminal. Sem terminal, a pergunta não aparece e nada é gravado. O app nunca chama `rtk telemetry` nem responde essa pergunta.

**O que foi observado com o RTK 1.3.0 (release) e o `develop` 771733e, compilados do repositório oficial** (saídas em `evidencias/rtk-v1.3.0-2026-12-13/` e `evidencias/rtk-2026-12-13/`, caminhos trocados por `/HOME`; com os mesmos passos, as duas versões só diferem no `--version`):

- `rtk init -g` sem terminal responde "não" para o `settings.json` e deixa o hook desligado, apesar de dizer "RTK hook registered" (D-17). Com `--auto-patch`, o `settings.json` recebe o hook e o RTK guarda `settings.json.bak`.
- A prévia (`--dry-run`) imprime cada arquivo que vai mudar, com o caminho absoluto no fim da linha. O app lê esses caminhos e soma aos arquivos conhecidos de cada agente para o backup. A prévia do Claude também cita `~/.config/rtk/filters.toml` (modelo de filtros globais) na primeira vez.
- O RTK grava cópias próprias sem citá-las na prévia: `settings.json.bak` (Claude) e `hooks.json.bak` (Codex, ao desativar). O app inclui essas cópias no backup, para o "Desfazer" voltar exatamente ao estado anterior (`files-written.txt`).
- `rtk init -g --uninstall` remove o hook, mas reescreve o `settings.json` sem a chave vazia `"hooks": {}` que existia antes e tira a quebra de linha final do `CLAUDE.md`. O "Desfazer" do app devolve os arquivos byte a byte como eram.
- No Codex, `rtk init -g --codex` sugere (sem aplicar) liberar a pasta do histórico do RTK no `config.toml` do Codex para que o histórico funcione dentro do sandbox `workspace-write`. O app não altera isso por conta própria.
- `rtk gain --all --format json` devolve `summary` (comandos, tokens de entrada e saída, economizados, média) e listas `daily`, `weekly` e `monthly`. O app mostra o resumo como estimativa do RTK.

## 4. Microsoft TokenEconomizer

**Requisitos.** Python 3.10 ou mais novo no `PATH`. Sem API key própria. O que aprende fica em `~/.tokeneconomizer`.

**Instalação gerenciada pelo app.**

1. Conferir Python ≥ 3.10 na mesma ordem do launcher oficial `plugin/scripts/te`: `python3`, `python3.15` … `python3.10`, `python` (no Windows, `python3` e `python`).
2. `git clone https://github.com/microsoft/TokenEconomizer.git <dados do app>/integrations/TokenEconomizer`.
3. Claude Code: `claude plugin marketplace add <caminho absoluto>` e `claude plugin install tokeneconomizer@tokeneconomizer`. No Windows, caminho absoluto com barras normais (`C:/…`).
4. Codex: `codex plugin marketplace add <caminho absoluto>` e `codex plugin add tokeneconomizer@tokeneconomizer`.
5. O app **não** aprova os hooks. O usuário precisa:
   - Claude Code: abrir `claude`, confiar na pasta e rodar `/tokeneconomizer:status`, permitindo o script.
   - Codex: abrir `codex`, escolher **Trust and continue** e em **Hooks need review** escolher **Trust all and continue**; os hooks valem a partir da sessão seguinte.
6. Claude Code: `/tokeneconomizer:toolprune refresh-catalog` uma vez por máquina e **de novo após cada atualização do Claude Code**. Não se aplica ao Codex. O app roda o mesmo comando pelo terminal (`te --host claude toolprune refresh-catalog`), que não gasta turno de modelo; o `te doctor` passa de "catalog not probed" para "catalog present".
7. Por conta: os comandos de plugin rodam com `CLAUDE_CONFIG_DIR` ou `CODEX_HOME` da conta escolhida, então cada pasta tem a sua lista de plugins. Se a pasta da conta não existir, o estado é "não instalado" sem chamar a CLI (o Codex recusa um `CODEX_HOME` inexistente), e a instalação cria a pasta com `0700` só quando o primeiro passo roda.

**Estado e diagnóstico (do terminal, sem custo de modelo).**

| Comando | Uso no app |
|---|---|
| `<clone>/plugin/scripts/te doctor` (ou `~/.tokeneconomizer/bin/te doctor` depois da primeira sessão) | Python, diretório de estado, agentes encontrados, log de erros, RTK detectado |
| `te --host claude status --json` / `te --host codex status --json` | o que aprendeu e fez no repositório e o custo das sessões |
| `te --host <agente> microskills`, `toolprune`, `config`, `repos --json` | telas de micro-skills, tool pruning, configuração e repositórios |
| `te --host <agente> toolprune restore [ITEM…]` | restaurar ferramentas removidas |
| `te config set CHAVE=VALOR … [--global]`, `te config unset …` | ativar e desativar mecanismos e aplicar perfis |

O launcher `~/.tokeneconomizer/bin/te` só existe depois da primeira sessão de um agente com o plugin; antes disso o app usa `<clone>/plugin/scripts/te`.

**Atualização (procedimento oficial por agente).**

| Agente | Passos |
|---|---|
| Claude Code | `git pull` no clone (README principal: o Claude Code roda o plugin direto do clone, campo `readFromFolder` da lista); nova sessão ou `/reload-plugins`; se o status continuar antigo, `claude plugin update tokeneconomizer@tokeneconomizer` (`plugin/README.md`) |
| Codex | `git pull` no clone e `codex plugin add tokeneconomizer@tokeneconomizer` de novo. Se os hooks mudaram, o Codex pede nova aprovação |

O app usa `git pull --ff-only`. "Procurar atualização" compara o commit do clone com `git ls-remote https://github.com/microsoft/TokenEconomizer.git HEAD` e só roda quando a pessoa pede. "Atualizar" só aparece quando o plugin foi instalado a partir do clone do app.

**Desinstalação (oficial).** Em cada repositório onde o plugin removeu ferramentas: `toolprune restore`. Depois:

- Claude Code: `claude plugin uninstall tokeneconomizer@tokeneconomizer` e `claude plugin marketplace remove tokeneconomizer`.
- Codex: `codex plugin remove tokeneconomizer@tokeneconomizer` e `codex plugin marketplace remove tokeneconomizer`.
- O app não apaga `~/.tokeneconomizer` nem o clone. A pasta `~/.tokeneconomizer` é compartilhada por todas as contas; apagar é uma decisão manual da pessoa (`plugin/README.md`, passo 3 opcional).

O app lista os repositórios com ferramentas removidas por `te --host <agente> repos --json` e põe um passo `toolprune restore` para cada um antes de remover o plugin.

**Como o resultado é decidido.** Nunca pelo código de saída: o `codex plugin remove` responde "Removed" mesmo sem nada instalado. Depois dos passos, o app lê de novo a lista do agente (`claude plugin list --json`, `codex plugin list --json`), o `te doctor` (catálogo) ou o `te status --json` (ferramentas aplicadas) e só então diz o que mudou.

**Mecanismos e chaves oficiais.**

| Mecanismo | Chave | Valores | Faz chamada de modelo? |
|---|---|---|---|
| Micro-skills | `microskills` | `off` (padrão), `envfacts`, `distiller`, `envfacts+distiller` (`on` é gravado assim) | só os que têm `distiller` (proponente a cada *k* sessões) |
| Tool pruning | `toolprune` | `auto` (padrão quando ligado), `propose` (espera `te toolprune apply`), `off` | não |
| Loop guard | `loopguard` | `nudge` (padrão), `off` | sim, o juiz e o redirecionamento, só quando um turno parece em loop |
| Importar histórico (só Claude) | `history_import` | `on`, `off` (padrão) | não |

Por sessão: `TE_DISABLE=1` desliga tudo; `TE_MICROSKILLS`, `TE_TOOLPRUNE`, `TE_LOOPGUARD` desligam um mecanismo.

**Onde o tool pruning escreve.** Claude Code: `.claude/settings.local.json` do repositório. Codex: `.codex/config.toml` do repositório (só em projeto confiável; nunca num `config.toml` versionado). O plugin mantém esses arquivos fora do Git por `.git/info/exclude`.

**Versões testadas pelo TokenEconomizer.** Claude Code 2.1.300 a 2.1.329; Codex 0.153.1 a 0.171.0 (Codex antes de 0.141.0 não roda hooks de plugin). As versões atuais (2.1.346 e 0.177.4) estão acima dessas faixas. O app mostra "versão não testada pelo TokenEconomizer" e não bloqueia.

## 5. RTK e TokenEconomizer juntos

Segundo o `plugin/README.md` do TokenEconomizer ("Using with rtk"): os dois não interferem. Eles usam ganchos diferentes do Claude Code: o RTK só o `PreToolUse` do Bash; o TokenEconomizer `SessionStart`, `UserPromptSubmit`, `PostToolUse`, `PostToolUseFailure`, `Stop` e `SessionEnd`. Medido neste ambiente (Linux, `main` 7993da5): o gancho do TokenEconomizer levou cerca de 115 ms por chamada de ferramenta (273 ms na primeira). O loop guard chama um modelo quando um turno parece preso, por isso fica desligado no perfil Econômica. O RTK reescreve comandos de shell antes de rodarem; o TokenEconomizer lê sessões, injeta contexto e observa resultados. O plugin lê comandos com prefixo `rtk` como o comando que eles envolvem, e `te doctor` informa o RTK instalado. Interação conhecida: com rtk 0.45.0, `rtk pytest` não imprime nada quando falta o pytest, e o plugin não aprende o fato correspondente.

O app nunca desativa um para instalar o outro. O diagnóstico combinado roda `rtk init --show`, `rtk init --codex --show` e `te doctor` e mostra os resultados lado a lado.

## 6. Perfis de custo

Os perfis só escrevem chaves oficiais do `te config`. A tela mostra a lista de chaves e quais fazem chamada de modelo antes de aplicar. Depois de `te config set`, o app lê `te config show` e mostra os valores que o plugin confirmou. O `te config set` recusa valores fora da lista com código 2 (por exemplo `microskills='bogus' not one of (...)`), e o app também recusa antes de rodar. Escopo: "Este projeto" (sem `--global`) ou "Todos os projetos" (`--global`); as configurações próprias de um repositório continuam valendo sobre as globais (`plugin/README.md`, Settings). Com `toolprune=propose`, a proposta só vale depois de "Aplicar proposta" (`te toolprune apply`).

| Perfil | `microskills` | `toolprune` | `loopguard` | Chamadas de modelo extras |
|---|---|---|---|---|
| Econômica | `envfacts` | `propose` | `off` | nenhuma |
| Equilibrada | `envfacts` | `auto` | `nudge` | só o juiz do loop guard, quando um turno parece preso |
| Completa | `envfacts+distiller` | `auto` | `nudge` | proponente de fatos a cada *k* sessões e juiz do loop guard |

O RTK não tem chamadas de modelo nos modos de hook; o `rtk-proxy` não é ativado por nenhum perfil.

## 7. Métricas

| Fonte | Comando | Como aparece |
|---|---|---|
| RTK | `rtk gain --all --format json` | "Tokens economizados segundo o RTK", com período e número de comandos |
| TokenEconomizer | `te --host <agente> status --json` | "Registro informado pelo TokenEconomizer": sessões, custo das sessões em tokens efetivos e gasto do próprio plugin. O plugin registra custo, não mede economia (`plugin/accounting.py`, `ledger.py`) |

As duas aparecem separadas, com a data da leitura. Nenhuma é somada à outra nem apresentada como economia financeira comprovada.

## 8. Contas separadas (várias empresas)

Cada conta do app é uma pasta de configuração por agente (D-22). O app só define a variável que a própria ferramenta documenta e nunca toca na credencial.

| Ferramenta | Variável | O que fica separado | Fonte |
|---|---|---|---|
| Claude Code | `CLAUDE_CONFIG_DIR` | configurações, histórico e login (no macOS, o item das Chaves é ligado à pasta) | `code.claude.com/docs/en/authentication.md`, "Log in with multiple accounts" e "Credential management" |
| Codex CLI | `CODEX_HOME` | `config.toml`, histórico e `auth.json` (`cli_auth_credentials_store = "file"` por padrão no 0.177.4) | `learn.chatgpt.com/docs/auth` |
| RTK 1.3.0 | lê as duas | hook ativado na pasta da conta | código do RTK: `src/hooks/init/mod.rs`, `init/codex.rs` |
| TokenEconomizer | lê as duas | o plugin é instalado em cada pasta de agente; o que ele aprende fica em `~/.tokeneconomizer` (ou `TOKENECONOMIZER_HOME`), separado por repositório e compartilhado entre contas | `tokeneconomizer/plugin/paths.py`, `trace/claude.py`, `plugin/denylist.py` (`main` 7993da5) |

Limites que o app mostra:

- Variáveis como `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `ANTHROPIC_PROFILE` ou `CLAUDE_CODE_USE_BEDROCK` passam na frente do login de qualquer pasta.
- O login do Anthropic Console sem chave de API fica fora da pasta e não é separado por conta (frase da documentação citada em D-22).
- O Codex recusa um `CODEX_HOME` que não existe; o app cria a pasta com permissão `0700` ao salvar a conta.

