# Registro de decisões de arquitetura

Cada decisão tem contexto, escolha e consequência. Uma decisão só muda com uma nova entrada que a substitua.

## D-01 · Tauri 2 com React, TypeScript, Vite e Tailwind

- **Contexto.** A v1 mantém a mesma lógica em Bash, Python, Swift e PowerShell (auditoria, A1).
- **Decisão.** Um único app em Tauri 2 (Rust no backend) com interface React + TypeScript + Vite + Tailwind CSS, para macOS, Windows e Linux.
- **Consequência.** Uma implementação da regra de negócio. O app depende do WebView do sistema (WKWebView, WebView2, WebKitGTK). Versões lidas no npm e no crates.io em 13/12/2026: `@tauri-apps/cli` 2.13.1, `tauri` 2.13.1, React 19.3.1, Vite 8.4.2, Tailwind 4.3.5, `@xterm/xterm` 6.0.0, `portable-pty` 0.9.0. As versões exatas ficam travadas nos arquivos de lock.

## D-02 · Núcleo em crate separado, sem Tauri

- **Decisão.** Toda regra de negócio fica no crate `aiw_core` (`apps/desktop/src-tauri/core`). O crate do app só registra comandos, a janela e o PTY.
- **Consequência.** `cargo test -p aiw_core` roda em qualquer runner, sem WebView, com CLIs simuladas e `HOME` temporário.

## D-03 · Capacidades das CLIs lidas da versão instalada

- **Contexto.** A v1 tinha listas fixas de esforço e permissão que ficaram desatualizadas (auditoria, I2, I3, I5).
- **Decisão.** Modelos, níveis de esforço e modos de permissão vêm de `codex debug models`, `codex --help` e `claude --help` da versão instalada, com cache por versão. Sem leitura confiável, o campo vira texto livre validado, com aviso.
- **Consequência.** O app acompanha atualizações das CLIs sem nova versão do app. Mudança no formato do `--help` é detectada por teste com as saídas guardadas em `docs/evidencias/`.

## D-04 · Esforço no Codex

- **Contexto.** O Codex 0.177.4 não tem flag de esforço, e `-c key=value` está marcado como "Deprecated" (auditoria, I4).
- **Decisão.** Enquanto `codex --help` listar `-c`, o app usa `-c model_reasoning_effort=<nível>` só com um nível que o catálogo do modelo escolhido declara. Se uma versão futura remover `-c` ou trouxer uma flag própria, o adaptador passa a usá-la. O app não grava esforço no `config.toml` do usuário.
- **Consequência.** Um teste de capacidade falha quando o `--help` deixa de listar `-c`, o que obriga a revisar esta decisão.

## D-05 · Permissão padrão do Claude Code sem flag

- **Contexto.** A v1 envia `--permission-mode default`, valor ausente da lista do 2.1.346 (auditoria, I3).
- **Decisão.** No modo Trabalhar o app não passa `--permission-mode`, deixando a CLI usar o padrão dela e o que o usuário configurou. No Planejar, `--permission-mode plan`. Outros modos só aparecem se estiverem na lista lida do `--help`, com aviso; `bypassPermissions` nunca aparece.

## D-06 · Execução de processos só com lista de argumentos

- **Decisão.** Um único módulo (`process`) chama programas externos, sempre com `program` + `args`, timeout e captura limitada. Não existe função que receba linha de comando em texto. Comandos configurados pelo usuário em Verificações são separados em argumentos e exibidos antes de rodar.
- **Consequência.** Elimina injeção por concatenação. No Windows, a `std::process::Command` do Rust (≥ 1.77.2) escapa argumentos de `.cmd`/`.bat` ou recusa a chamada. Para sessões no terminal integrado, que não passam pela `std::process::Command`, o app recusa antes de abrir qualquer argumento com `& | < > ^ % ! "` ou quebra de linha quando o programa é um `.cmd`/`.bat` (`launch::check_cmd_shim`).
- **Única exceção: PATH do shell de login.** Apps abertos pelo Finder ou por um lançador recebem um PATH mínimo e não achariam `codex`, `claude` nem `rtk`. Na abertura, o app roda uma vez `$SHELL -l -i -c` com um texto fixo, escrito no código, que só imprime `$PATH` entre marcadores (`core/src/pathenv.rs`). Nada do usuário entra nesse texto, o tempo limite é 5 s e, se falhar, o app segue com o PATH atual mais as pastas comuns (Homebrew, npm, Cargo, Bun, Volta, `~/.local/bin`, `~/.claude/local`). No Windows isso não roda.

## D-07 · Fluxo único para alterar configuração

- **Decisão.** RTK, plugins do TokenEconomizer, perfis de custo e restaurações passam por `changeplan`: prévia → lista de arquivos com o conteúdo guardado → backup com manifesto → autorização explícita → comando oficial → verificação oficial → registro. Se os arquivos mudarem entre a prévia e a aplicação, a aplicação é recusada.
- **Consequência.** Toda alteração tem backup e pode ser desfeita pela tela de Backups.

## D-08 · Estado em um arquivo, gravação atômica

- **Decisão.** `state.json` com versão de esquema no diretório de dados do app. Gravação em arquivo temporário no mesmo diretório, `fsync` e `rename`. Leitura tolerante: arquivo corrompido é preservado com outro nome e o app começa com estado vazio, avisando.

## D-09 · Worktrees próprios em vez do `--worktree` das CLIs

- **Contexto.** Codex e Claude Code têm `--worktree`, cada um com seu próprio gerenciamento.
- **Decisão.** O app cria worktrees com `git worktree add -b`, no padrão da v1 (`<projeto>-<agente>-<tarefa>`, branch `assistente/<agente>-<tarefa>`), e abre o agente dentro dele. Assim os dois agentes usam o mesmo mecanismo, a tela de Worktrees vê todos, e a proteção contra remoção com alterações vale para todos.

## D-10 · Terminal integrado com alternativa externa

- **Decisão.** PTY com `portable-pty` e xterm.js. A opção "Abrir no terminal do sistema" continua disponível. O PTY só vira padrão depois de passar no CI das três plataformas.

## D-11 · TokenEconomizer: clone oficial gerenciado

- **Decisão.** Um clone de `github.com/microsoft/TokenEconomizer` em `<dados do app>/integrations/TokenEconomizer`, atualizado com `git pull --ff-only`. O app não empacota cópia própria do plugin e não implementa compressor próprio.
- **Consequência.** O clone precisa ficar no lugar (Claude Code e Codex rodam o plugin a partir dele). O app mostra o commit em uso.

## D-12 · Registro compartilhado entre agentes em Markdown

- **Decisão.** O andamento continua no arquivo de andamento da v1 (`DOCS/ANDAMENTO.md`, `DOCS/PROGRESS.md` ou `DOCUMENTOS/PROGRESO.md`), com seções fixas por checkpoint. Os dois agentes leem Markdown nativamente, e projetos da v1 continuam compatíveis.

## D-13 · Idiomas

- **Decisão (atualizada com a escolha do dono do projeto, 13/12/2026).** Dez idiomas na interface: inglês (padrão e referência), português do Brasil, espanhol, francês, alemão, italiano, chinês simplificado, japonês, coreano e russo. O app abre em inglês; "Automático" segue o idioma do sistema, lido pelo backend. Um arquivo JSON por idioma, com teste de paridade de chaves e de marcadores contra o inglês. Textos vindos do backend são códigos de mensagem, traduzidos na interface. O README terá os mesmos dez idiomas na Fase 10.
- **Consequência.** Cada texto novo entra nos dez arquivos, ou o teste falha. As traduções iniciais foram feitas sem revisão de falante nativo; a revisão é recomendada antes da publicação.

## D-14 · Nome e repositório

- **Decisão (escolha do dono do projeto, 13/12/2026).** Produto: **AI Assistant Workspace**, subtítulo "for Codex CLI & Claude Code". Repositório renomeado para `AI-Assistant-Workspace-Codex-Claude` na Fase 10, junto com a publicação.
- **Pendente.** Número da versão pública (a v1 já publicou as tags `v1.0` e `v1.0.1`).

## D-15 · Recomeço do zero

- **Decisão (escolha do dono do projeto, 13/12/2026).** A `rewrite/v2` é uma branch nova, sem o histórico e sem nenhum arquivo da v1, nem os dados reaproveitáveis (biblioteca, regras de backup, padrões de segredos). Esses conteúdos são escritos de novo. Na Fase 10, a `main` passa a ser a v2, e a branch `backup/v1-pre-v2`, as releases e as tags `1.0`, `v1.0` e `v1.0.1` são apagadas.
- **Consequência.** Depois da Fase 10, a única cópia da v1 é o arquivo `rewrite-v2.bundle` nos arquivos do projeto. A importação de dados da v1 (Fase 9) continua possível, porque lê os arquivos de preferências no computador do usuário, não o código da v1. Apagar releases e tags não tem volta e quebra os links de download e a atualização de quem usa a v1.

## D-16 · Sem `freezePrototype` no Tauri

- **Decisão.** A opção `app.security.freezePrototype` fica desligada (padrão do Tauri).
- **Motivo, verificado no app real.** Com ela ligada, a interface abria em branco no WebKitGTK: o xterm.js atribui `toString` a um objeto comum e, com `Object.prototype` congelado, o JavaScript em modo estrito lança `TypeError: Attempted to assign to readonly property`. No Chromium (testes no navegador) o erro não aparecia, porque o congelamento só existe dentro do app. O terminal integrado é requisito (D-10).
- **Consequência.** A proteção contra poluição de protótipo desse recurso deixa de existir. O que impede código de fora continua igual: CSP sem `unsafe-inline` nem origens remotas em `script-src`, nenhum conteúdo remoto carregado, a interface sem acesso direto a arquivos ou processos e só comandos tipados do backend.

## D-17 · RTK: estado só pela verificação do próprio RTK

- **Decisão.** O app considera o hook do RTK ativo somente quando `rtk init --show` (Claude) ou `rtk init --codex --show` (Codex) diz isso nas linhas que começam com `[ok]`. Claude: `[ok] Hook:` **e** `[ok] settings.json:`. Codex: `[ok] Global hook:`. A mensagem de sucesso do comando e o código de saída não bastam.
- **Motivo, verificado com o RTK 1.3.0 e o `develop` (0.49.0).** Sem terminal, `rtk init -g` responde "não" à pergunta de alterar o `settings.json`, imprime "RTK hook registered (global)", sai com código 0 e deixa o hook desligado. O próprio `--show` mostra `[--] Hook: not found` e `[warn] settings.json: PreToolUse hook missing`. Por isso o app passa `--auto-patch` (a prévia lista o `settings.json` antes da autorização) e confere com `--show` depois.
- **Codex.** O Codex 0.177.4 só roda hooks novos ou alterados depois que a pessoa confia neles na própria interface do Codex ("Hooks need review"). O app não tem como ler essa confiança por um comando oficial, então mostra "Ativo" com o aviso de que o Codex vai pedir a confirmação.
- **Identidade.** Antes de qualquer `init`, `rtk gain --all --format json` precisa responder com o relatório do RTK. Um programa chamado `rtk` que não seja o RTK (como o Rust Type Kit do crates.io) nunca recebe `init`.


## D-18 · Estrutura dos projetos novos (melhorias sobre a v1)

- **Decisão (aprovada pelo dono do projeto, 13/12/2026).** Projetos novos usam a estrutura abaixo. Projetos da v1 abrem como estão; o app oferece converter, com backup dos originais em `DOCS/LEGADO/`.
  1. **Um texto para os dois agentes.** As instruções ficam dentro do `AGENTS.md`, que o Codex carrega em toda sessão. O `CLAUDE.md` contém `@AGENTS.md` e, abaixo, só o que for específico do Claude Code.
  2. **Pedidos prontos como skills.** Cada pedido vira `.agents/skills/<nome>/SKILL.md` (Codex) e `.claude/skills/<nome>/SKILL.md` (Claude Code), gerados do mesmo texto. O agente só carrega o conteúdo quando usa; a pessoa chama com `$nome` no Codex ou `/nome` no Claude.
  3. **Instruções curtas.** O app mostra o tamanho e avisa acima de 200 linhas (recomendação da Anthropic) e perto de 32 KiB (limite do Codex).
  4. **Continuar com um clique.** "Continuar" abre o agente com o pedido inicial de ler o arquivo de andamento, que segue sendo a ponte entre os dois agentes (a memória automática de cada um não é compartilhada).
  5. **Modelos nos 10 idiomas** da interface (D-13). Nomes de pasta da v1 mantidos em pt-BR, inglês e espanhol.
- **Motivo.** Na v1, o `AGENTS.md` só dizia "leia INSTRUCOES/PROJETO.md": o Codex precisava decidir abrir o arquivo, e o `@` de importação só funciona no Claude Code. Os pedidos em `PROMPTS/` precisavam ser colados.
- **Fontes, lidas em 13/12/2026.** Claude Code: `code.claude.com/docs/en/memory` (AGENTS.md lido direto desde a 2.1.277 quando não há `CLAUDE.md`; `@AGENTS.md` recomendado quando há; meta de menos de 200 linhas; imports não reduzem o custo de contexto). Codex: `learn.chatgpt.com/docs/customization/overview` e `learn.chatgpt.com/docs/build-skills.md` (`.agents/skills` do diretório atual até a raiz do repositório; a lista de skills usa no máximo 2% do contexto). `project_doc_max_bytes = 32768` lido no binário do Codex 0.177.4.

## D-19 · Aparência: referência macOS 27

- **Decisão (pedido do dono do projeto, 13/12/2026).** A referência visual é o macOS 27 (Golden Gate): barra lateral de ponta a ponta (não flutuante) com ícones coloridos, barra de ferramentas uniforme, cantos e sombra da janela vindos do próprio sistema, claro e escuro, e respeito a "Reduzir transparência" e "Aumentar contraste".
- **Leveza.** Transparência só onde o sistema oferece o material nativo (efeito de janela do Tauri no macOS); nada de camadas de desfoque em CSS, que pesam na GPU sem ganho de leitura.
- **Fontes.** MacRumors, 09/06/2026 ("macOS Golden Gate: Liquid Glass") e 10/06/2026 ("How Liquid Glass is changing in iOS 27").

## D-20 · Sessão no terminal do sistema

- **Decisão (pedido do dono do projeto, 13/12/2026).** Cada sessão pode abrir no terminal do próprio app ou no terminal do sistema: Terminal da Apple no macOS (com perfil opcional, como o preto "Pro"), GNOME Terminal, Konsole, Xfce Terminal ou XTerm no Linux, e uma janela de console nova no Windows. A escolha fica no formulário e o padrão nas preferências do terminal.
- **Exceção controlada à D-06 no macOS.** O Terminal da Apple só executa um comando de shell, não uma lista de argumentos. O app grava um script `sh` na pasta privada de dados (`0700`, arquivo `0600`), com todo valor entre aspas simples por `sh_quote`. O script se apaga ao começar, entra na pasta do projeto com `cd` e troca de processo para o agente com `exec`. Sobras com mais de um dia são removidas.
- **Perfil do Terminal.** Um AppleScript fixo recebe o caminho do script e o nome do perfil só por `argv`, nunca como código. A lista de perfis vem de outro AppleScript fixo. Por isso o app declara `NSAppleEventsUsageDescription` (`Info.plist`) e `com.apple.security.automation.apple-events` (`entitlements.plist`); o macOS pede autorização na primeira vez.
- **Linux e Windows.** Programa e argumentos continuam como lista. As variáveis de conta (D-22) entram como `/usr/bin/env NOME=valor programa …` no Linux e pelo ambiente do processo no Windows. Nomes de variável são conferidos e um caminho de programa com `=` é recusado.
- **Verificado.** Testes do script com valores hostis executados por um `sh` real; XTerm real no Linux abriu o Claude Code na pasta certa e com a variável da conta (`/proc/<pid>/environ`). **Falta o Mac:** Terminal, perfis e o pedido de autorização só podem ser conferidos lá.

## D-21 · Aparência, modo foco e carregamento dos idiomas

- **Decisão (pedido do dono do projeto, 13/12/2026).** Temas Sistema, Claro, Escuro e Preto (fundo `#000`, bom para telas OLED e para quem trabalha só com terminais), cor de destaque (as 8 cores do sistema da Apple ou a padrão), barra lateral recolhível, modo foco (só os terminais) e 8 temas de terminal (Igual ao app, Preto, Claro, Grafite, Meia-noite, Floresta, Areia, Alto contraste). Tudo fica salvo no próprio app, menos o modo foco, que começa desligado.
- **Atalhos.** macOS: ⌘1–8 para as páginas, ⌃⌘S para a barra lateral, ⇧⌘F para o modo foco. Linux e Windows: Ctrl+1–8, Ctrl+Shift+S, Ctrl+Shift+F. O terminal integrado deixa esses atalhos passarem; o resto do teclado continua indo para o agente.
- **Filtro de sessões.** Por agente, conta, projeto e "só as ativas", com o contador "n de m". As sessões escondidas continuam rodando.
- **Contraste.** O tema Alto contraste tem razão de pelo menos 4,5:1 entre o texto e o fundo e em 6 cores ANSI (teste automático). "Aumentar contraste" do sistema (`prefers-contrast: more`) reforça bordas e textos secundários.
- **Leveza.** Os 9 idiomas além do inglês passaram a ser carregados só quando escolhidos. O pacote principal da interface caiu de 466 KB (gzip 138 KB) para cerca de 340 KB (gzip 103 KB), abaixo do que era antes desta etapa (393 KB, gzip 119). O idioma salvo é carregado antes da primeira tela, para não piscar em inglês.

## D-22 · Contas separadas por empresa

- **Decisão (pedido do dono do projeto, 13/12/2026).** O app pode guardar várias contas (por exemplo, uma por empresa). Cada conta é só um nome, uma cor e uma pasta de configuração por agente. A sessão roda com `CLAUDE_CONFIG_DIR=<pasta>` (Claude Code) ou `CODEX_HOME=<pasta>` (Codex). A conta "Padrão" não define nada e usa `~/.claude` e `~/.codex`.
- **Fontes oficiais, lidas em 13/12/2026.** Claude Code: `code.claude.com/docs/en/authentication.md` ("Log in with multiple accounts": uma `CLAUDE_CONFIG_DIR` por conta; no macOS o item das Chaves é ligado à pasta). Codex: `learn.chatgpt.com/docs/auth` (`codex login` grava a credencial em `CODEX_HOME`; o padrão `cli_auth_credentials_store = "file"` foi confirmado no binário 0.177.4).
- **RTK e TokenEconomizer.** O RTK 1.3.0 lê `CLAUDE_CONFIG_DIR` (`src/hooks/init/mod.rs`) e `CODEX_HOME` (`init/codex.rs`), por isso o estado e a ativação do hook são feitos por conta. O TokenEconomizer também lê as duas variáveis (registros das sessões e arquivos do Codex), mas guarda o que aprende em `~/.tokeneconomizer`, por repositório, compartilhado entre contas (`plugin/paths.py`); a Fase 6 trata disso.
- **Sem senhas nem tokens.** O app nunca lê nem grava credenciais. Entrar e sair rodam `claude auth login|logout` e `codex login|logout` no terminal do próprio app, com a variável da conta; o estado é lido depois por `claude auth status --json` e `codex login status`. O arquivo `accounts.json` guarda só nome, cor e pastas.
- **Formas de entrar (as mesmas da v1, mais SSO).** Claude: assinatura (padrão), `--console` e `--sso`. Codex: ChatGPT no navegador (padrão) e `--device-auth`, para quando o navegador ou o localhost falham. As flags foram conferidas no `--help` real (`evidencias/auth-2026-12-13/`), e uma combinação que a CLI não tem é recusada antes de rodar.
- **Limite documentado.** "Separate directories don't keep two Claude Console sign-ins without an API key apart, because Claude Code stores that kind of sign-in outside the configuration directory." A tela mostra isso ao escolher o Console e orienta a criar a chave de API durante o login.
- **Avisos mostrados.** `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `ANTHROPIC_PROFILE`, `CLAUDE_CODE_USE_BEDROCK/VERTEX/FOUNDRY` e o par `ANTHROPIC_FEDERATION_RULE_ID` + `ANTHROPIC_ORGANIZATION_ID` passam na frente do login de cada pasta (ordem de prioridade da documentação). O app mostra quais estão definidas, só pelo nome.
- **Pastas.** Sugeridas a partir do nome (`~/.claude-<nome>`, `~/.codex-<nome>`), criadas com permissão `0700` porque o Codex recusa um `CODEX_HOME` inexistente. Duas contas não podem usar a mesma pasta, nem a pasta padrão. Remover uma conta não apaga a pasta, que contém o login e o histórico dela.
- **Verificado no app real (Linux, Xvfb).** Conta "Empresa B" criada; `claude auth login` abriu o fluxo oficial com a pasta da conta; `codex login --device-auth` rodou com `CODEX_HOME` da conta e respondeu com o erro real de rede deste ambiente (o `auth.openai.com` é bloqueado aqui), e o app leu "Não conectado" depois; sessões do Claude e do Codex como "Empresa B" e como "Padrão" ao mesmo tempo, cada processo com a sua variável (ou nenhuma) em `/proc/<pid>/environ` e gravando só na sua pasta. **Falta o Mac:** login completo e item das Chaves por pasta.

## D-23 · TokenEconomizer gerenciado por agente e por conta

- **Decisão.** O app instala, atualiza e remove o plugin oficial da Microsoft só com os comandos do README e do `plugin/README.md` (`main` 7993da5, lidos em 13/12/2026), um passo de cada vez, no terminal do próprio app. A pessoa vê a lista de passos antes e aperta "Executar passos". Os programas e argumentos são escolhidos no backend; a interface só nomeia a ação, o agente, a conta e o projeto.
- **Uma cópia oficial.** O clone fica em `<dados do app>/integrations/TokenEconomizer`. O app só usa a pasta se o `remote` for `github.com/microsoft/TokenEconomizer` (https ou ssh); outra pasta no lugar aparece como "Pasta não oficial" e nada é instalado a partir dela.
- **Por conta.** Os comandos de plugin rodam com `CLAUDE_CONFIG_DIR` ou `CODEX_HOME` da conta escolhida (D-22). O que o plugin aprende fica em `~/.tokeneconomizer`, por repositório, compartilhado entre as contas; a tela diz isso.
- **Estado só pelo que as ferramentas dizem.** Instalado: `claude plugin list --json` e `codex plugin list --json`. Catálogo do Claude: `te doctor`. Configuração: `te config show`. Projeto: `te --host <agente> status --json` e `te microskills`. Códigos de saída não decidem sucesso (o `codex plugin remove` responde "Removed" mesmo sem nada instalado).
- **Custos.** Os perfis Econômica, Equilibrada e Completa só escrevem `microskills`, `toolprune` e `loopguard`. A tela marca os valores que chamam modelo pela CLI do agente (proponente de fatos e juiz do loop guard). O registro do `te status` é custo das sessões e gasto do próprio plugin, em tokens efetivos; o plugin não mede economia, e o app não soma nada ao RTK nem mostra dinheiro.
- **Versões.** A tabela "Supported versions" do README é lida do clone. Fora da faixa, o app avisa "não testada" e não bloqueia. Hoje: Claude Code 2.1.346 (testado até 2.1.329) e Codex 0.177.4 (testado até 0.171.0).
- **Achados no app real e corrigidos.** (1) Uma conta cuja pasta do Codex não existe fazia a lista falhar ("CODEX_HOME points to …, but that path does not exist"). Agora a pasta ausente conta como "não instalado" sem chamar a CLI, e a instalação cria a pasta com `0700` só quando o primeiro passo roda. (2) Rótulos ocultos para leitores de tela (`sr-only`) faziam a janela inteira rolar ao chegar no fim da página; o `<main>` passou a ser o contêiner posicionado.
- **Peso.** A tela Integrações (RTK e TokenEconomizer) passou a carregar só quando é aberta: o pacote principal ficou em 328 KB (gzip 101), menor que antes desta fase (340 KB, gzip 103); a tela é um arquivo de 51 KB (gzip 12).
- **Não feito.** O app não aprova os hooks pela pessoa (o próprio agente pede na primeira sessão), não apaga `~/.tokeneconomizer` nem o clone, e não usa `local_model=fm` (modelo do macOS 27, a testar no Mac).

## D-24 · Projetos da v1 organizados para a estrutura nova

- **Pastas por idioma.** pt-BR e espanhol mantêm os nomes de pasta da v1 (`DOCS/ANDAMENTO.md`, `ANEXOS/`, `CODIGO/`, `DOCS/LEGADO/`; em espanhol `DOCUMENTOS/PROGRESO.md`, `ADJUNTOS/`, `DOCUMENTOS/LEGADO/`). Inglês e os outros sete idiomas usam os nomes em inglês da v1 (`DOCS/PROGRESS.md`, `ATTACHMENTS/`, `CODE/`, `DOCS/LEGACY/`), com o texto dos arquivos no idioma escolhido. O idioma de um projeto existente é lido pelas pastas e pelo título do arquivo de andamento.
- **Organizar.** A prévia lista cada mudança e gera um token; aplicar com o projeto mudado desde a prévia é recusado. Antes de qualquer escrita, os originais são copiados para `DOCS/LEGADO/organize-<data>/` com um `LEIA-ME.txt`, e cada cópia é comparada byte a byte com o original; se uma não bater, nada é alterado. Nada é apagado: `INSTRUCOES/PROJETO.md` e `PROMPTS/` são movidos para essa pasta.
- **Conteúdo.** O texto de `INSTRUCOES/PROJETO.md` vai para o `AGENTS.md`; o que o `AGENTS.md` antigo tinha além do bloco gerado pela v1 fica em "Notas mantidas". O `CLAUDE.md` passa a ser `@AGENTS.md` mais uma seção só do Claude. Cada arquivo de `PROMPTS/` vira uma skill nos dois agentes.
- **Achado no app real e corrigido.** As skills migradas ainda diziam "Leia INSTRUCOES/PROJETO.md", um arquivo que a própria organização move. Agora a referência é trocada por `AGENTS.md` (`organize::retarget`). Conferido: `loja-v1b` organizada pelo app, nenhum arquivo do projeto cita mais o caminho antigo.
- **Formato das skills (fontes lidas em 14/12/2026).** Claude Code: `.claude/skills/<nome>/SKILL.md` com `disable-model-invocation: true`, para que só a pessoa chame com `/nome`. Codex: `.agents/skills/<nome>/SKILL.md` mais `agents/openai.yaml` com `policy: allow_implicit_invocation: false`, chamada com `$nome`. Nomes: letras minúsculas, números e hífens, até 64.

## D-25 · Backup ZIP e restauração

- **Regras.** As 52 regras de exclusão da v1, reescritas (`archive::EXCLUDES`): dependências, resultados de build, caches, logs, `.env*` (menos `.env.example`), chaves e o histórico do Git (`.git`). A tela diz isso, inclusive o `.git`. Links não são guardados. A prévia gera um token; se arquivos forem adicionados ou removidos depois dela, o backup é recusado. O ZIP não pode ser salvo dentro do próprio projeto.
- **Restauração.** Sempre numa pasta nova com o nome do ZIP, nunca por cima de uma existente. Cada entrada é conferida antes de qualquer escrita (caminho absoluto, `..`, `\`, `:`, nomes repetidos ignorando maiúsculas, links, criptografia, compressão desconhecida, mais de 100 000 entradas, mais de 20 GiB no total, espaço livre no destino). Tudo é extraído numa pasta oculta `0700` e renomeado no fim.
- **Achados no app real e corrigidos.** (1) Os ZIPs do app guardam o projeto dentro de uma pasta (`loja/…`), e a restauração criava `loja-<data>/loja/…`: o app abria a pasta de fora, sem instruções. Agora, quando tudo está dentro de uma pasta só, o conteúdo dela vai direto para a pasta nova, e a prévia avisa. ZIPs com arquivos na raiz ou com várias pastas são restaurados como estão. (2) A pasta restaurada ficava com `0700`; agora fica `0755` depois de completa. (3) Um ZIP que sumiu mostrava "No such file or directory" sem caminho; agora mostra o caminho.
- **Dependências.** `zip` (só Stored e Deflate, com `flate2` no backend Rust puro) e `libc` (espaço livre por `statvfs`). O `zip` 9.9 exige Rust 1.89, por isso `rust-version = "1.89"` no workspace.

## D-26 · Git e worktrees

- **Só leitura no Git.** Estado, diff, commits e branches são lidos; o app nunca faz commit, merge nem push. As mudanças aparecem com uma palavra ("Modificado", "Apagado", "Novo"), e as letras do `git status` ficam na dica.
- **Repositório novo.** "Iniciar um repositório Git" roda `git init --initial-branch=main`, a menos que a configuração da pessoa já defina `init.defaultBranch`, que é respeitada. Git anterior à 2.28 recebe `git init` simples. Nenhum commit é feito.
- **Worktrees.** Um worktree começa de um commit: num repositório sem commits, a tela avisa antes e desliga "Criar" (antes só falhava ao criar). Quando a pasta principal tem mudanças sem commit, a tela avisa que elas não vão para o worktree.
- **Remoção com arquivos ignorados (mudança de regra).** Antes, qualquer arquivo ignorado impedia remover, então um projeto JavaScript com `node_modules/` nunca podia ser removido pelo app. Agora: mudanças e arquivos não rastreados continuam bloqueando; arquivos ignorados são listados pelo nome na confirmação (até 20), e o backend só remove se a lista confirmada for exatamente a atual. Um `.env` ignorado que aparece depois da confirmação faz a remoção ser recusada. Sem `--force`, e a branch fica.

## D-27 · Textos, números e tamanhos

- **Plural pelas regras de cada idioma.** Mensagens com quantidade usam `{count, plural, one {…} other {…}}`, resolvido por `Intl.PluralRules` (nativo, sem biblioteca). Cada dicionário escreve só as formas do seu idioma: russo usa `one`, `few` e `many`; chinês, japonês e coreano não precisam. Um teste confere que todo bloco de plural de todos os idiomas é lido para 0, 1, 2, 5 e 21.
- **Tamanhos em base 10.** 1 kB = 1000 bytes, como o Finder do macOS desde o 10.6; os nomes das unidades vêm do `Intl.NumberFormat`.
- **Erros.** A mensagem traduzida recebe só o detalhe (o caminho, o nome), nunca o código interno junto.
- **Código e caminhos.** Ligaduras de fonte desligadas em texto monoespaçado: `<!--` e `->` aparecem como foram escritos.

## D-28 · Diagnóstico, atualizações, Configurações e paleta

- **Verificações oficiais, só leitura.** O app roda `codex doctor --json` e `claude doctor`, os comandos que cada CLI oferece (conferidos na ajuda de cada um, em `evidencias/diag-2026-12-14/`). O JSON do Codex é lido campo a campo (`overallStatus`, `checks`, `status` ok/warning/fail); a saída 1 do Codex quando algo falha é esperada e lida. O `claude doctor` sem terminal imprime texto e termina em "N warnings found"; o app mostra o texto e conta os avisos. Os dois rodam a partir da pasta pessoal, porque o `claude doctor` lê configurações da pasta atual sem pedir confiança, e com a pasta de configuração da conta escolhida. Tempo limite de 90 s (Codex) e 60 s (Claude). Nada é instalado nem alterado.
- **Relatório para compartilhar.** Markdown em inglês, para colar numa issue, montado no backend com as mesmas leituras: sistema, versão do app, idioma, ferramentas, resultado das verificações (detalhes só das que não passaram) e até 50 erros do app nesta sessão (só código e detalhe, guardados na memória). Antes de mostrar, saem os segredos (mesmos padrões de `secrets`), endereços de e-mail e a pasta pessoal, que vira `~`. "Salvar como…" aceita só `.md` e `.txt`, grava de forma atômica e refaz o texto no backend: a interface nunca manda texto livre para ser gravado. Nenhum arquivo de projeto nem nome de conta entra.
- **Atualizações.** Só quando a pessoa pede: `git ls-remote --tags --refs` nos repositórios oficiais (`openai/codex` com tags `rust-v…`, `anthropics/claude-code` com `v…` e o próprio app com `v…`). Só versões exatas `X.Y.Z` contam; pré-lançamentos (`-alpha`, `-beta`) são ignorados. "Atualizar" roda `codex update` ou `claude update` (comandos oficiais) num terminal visível, e o resultado é conferido lendo a versão antes e depois, como no RTK (D-17). O app não se atualiza sozinho; ele aponta para a página de Releases.
- **Configurações.** Uma página com Aparência, Terminal, Atalhos, Privacidade e dados (pasta de dados com "Mostrar pasta" e "Redefinir preferências da interface", que volta tema, cor, idioma, barra lateral e terminal ao estado da primeira abertura sem tocar em projetos, contas e biblioteca) e Sobre.
- **Paleta de comandos.** ⌘K no Mac e Ctrl+Shift+P no Windows e no Linux, porque lá o Ctrl+K é do terminal. Páginas, ações, projetos recentes, temas e idiomas; a busca ignora acentos. Configurações, Diagnóstico e a paleta carregam só quando abertos: o pacote inicial cresceu 11,7 kB (366,4 kB, 113,2 kB com gzip) e os três somam 29 kB separados.
- **Credenciais dentro dos arquivos do backup.** Além das regras de nome (D-25), a prévia procura chaves no conteúdo dos arquivos que iriam para o ZIP: só texto (binários pulados), até 1 MiB por arquivo e 64 MiB no total; acima disso a tela avisa que a busca foi parcial. Mostra arquivo e linha (até 50) e "Deixar esses arquivos fora do ZIP" vem marcado. O backend recusa um nome que não está na prévia.
- **Acessibilidade.** Um teste lê `app.css` e confere contraste de pelo menos 4,5:1 para todo texto sobre fundo, superfície e barra lateral nos três temas e nas cores de "Aumentar contraste". Para passar, a cor de destaque padrão do tema claro ficou `#0c795e`. Tab fica preso dentro dos diálogos. O seletor de idioma não tinha nome acessível e agora tem. O anel de foco geral foi para `@layer base`, para que campos que mostram o foco pela borda não mostrem dois indicadores.

## D-29 · Importar da versão 1

- **Só o que a v1 guardava, lido do código dela.** A v1 tinha o estado em três lugares (auditoria A4): a pasta de estado dos lados Bash, PowerShell e Python (`$ASSISTENTE_STATE_DIR`, ou `~/Library/Application Support/Assistente IA Mac` no Mac, `${XDG_STATE_HOME:-~/.local/state}/assistente-ia` no Linux e no painel Python, `%LOCALAPPDATA%\Assistente IA` no Windows) e as preferências do app do Mac (`dev.anglerson.assistente-ia`). O app abre uma lista fixa de arquivos: `recents`, `language`, `desktop.json` (só `favorites`, `parent` e `language`) e, para cada projeto da lista, `projects/<SHA-256 do caminho>/` (`tool`, `<tool>.model`, `<tool>.effort`, `<tool>.mode`), além de `.assistente-ia/tool` dentro do projeto. No Mac, `pinnedProjects` e `projectParent` são lidos com `defaults export dev.anglerson.assistente-ia -` (XML na saída padrão, conforme `man defaults`).
- **Nunca credenciais.** Nenhum outro arquivo é aberto, nem por nome: um `auth.json` ou `.env` na mesma pasta não aparece em lugar nenhum. Links não são seguidos; arquivos acima de 64 KiB são ignorados; um valor que parece credencial é descartado; modelo e esforço só entram se forem nomes simples, a mesma regra do perfil de projeto (letras, números e `-_.:/[]`), e ainda são conferidos com a CLI instalada quando a sessão abre (D-03).
- **Prévia e escolha.** A tela mostra cada projeto com favorito, agente, modelo, esforço e modo; pastas que não existem mais aparecem e não podem ser marcadas. A pasta dos projetos novos e o idioma vêm marcados só quando o app novo ainda não tem os seus. Ao importar, o backend lê tudo de novo e recusa (`migration.changed`) se um projeto marcado sumiu da lista depois da prévia.
- **O app novo manda.** Um projeto que já está na lista mantém nome, horário e perfil; só vira favorito ou ganha o perfil se não tinha. Importar duas vezes não muda nada. A lista segue com 20 recentes além dos favoritos, e a tela diz quantos não couberam.
- **Datas.** A v1 não guardava datas. O mais recente recebe a hora em que a lista foi gravada e cada um depois dele um segundo a menos, o que mantém a ordem.
- **Fica de fora, com o motivo na tela.** O uso de tokens da barra de status antiga, as chaves de RTK desligado, os comandos de verificação (`checks.json`) e outras opções do painel e do app do Mac. A biblioteca da v1 eram só pedidos prontos, sem pedidos da pessoa, e o andamento fica dentro de cada projeto (a "Organizar" da D-24 já cuida dele).
- **Pasta dos projetos novos.** Novo no app: "Novo projeto" já abre na última pasta usada, ou na que veio da v1.
- **Aviso único.** A Visão geral oferece a importação uma vez quando acha dados da v1 (só olha nomes de arquivo, sem abrir processos ao iniciar); depois de importar ou de "Agora não", fica só em Configurações › Versão anterior.
- **Dependência.** `sha2` 0.11 no núcleo, que já vinha no app pelo Tauri: nenhum pacote novo no `Cargo.lock`.
