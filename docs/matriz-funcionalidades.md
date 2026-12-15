# Matriz de funcionalidades: v1 → v2

Cada linha diz o que a v1 faz, o que a v2 vai fazer, em que fase entra e como será provado. "Pronto" só é marcado com o teste citado passando e, quando a função depende de interface ou de CLI real, com a verificação manual registrada em `docs/evidencias/`.

Legenda de estado: ○ planejado · ✱ em andamento · ✓ pronto e verificado.

## Agentes

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Detectar Codex e Claude, versão e caminho | sim | sim, com caminho absoluto usado | 3–4 | CLI simulada (`core/tests/tools.rs`) + app real no Linux (`evidencias/fase-4.md`); falta o Mac do dono | ✱ |
| Verificar login | texto | `codex login status`, `claude auth status --json` | 4 | testes com as saídas reais (deslogado) e simuladas (logado, erro); chave de API nunca exibida; app real mostrou "Signed out" para os dois; falta "logado" no Mac | ✱ |
| Diagnóstico do agente | não | `codex doctor --json`, `claude doctor` | 8 | `core/tests/diagnostics.rs` com as saídas reais do Codex 0.177.4 e do Claude Code 2.1.347; app real: 2 problemas, 2 avisos e 17 verificações passando no Codex, 5 avisos no Claude (`evidencias/fase-8.md`) | ✓ |
| Modelos e esforço da versão instalada | listas fixas | lidos da CLI (D-03) | 4 | testes com as saídas reais em `evidencias/cli-2026-12-13`; app real listou os modelos de `codex debug models` | ✓ |
| Nova sessão, continuar última, histórico | sim | sim, no terminal integrado ou no do sistema | 4 | argumentos conferidos por teste; sessões reais do Codex 0.177.4 e do Claude Code 2.1.346 abertas no app no Linux, com teclado e troca de abas; falta o Mac | ✱ |
| Vários terminais ao mesmo tempo | um por janela do sistema | abas, lado a lado e grade no app | 4 | app real: 3 sessões (Claude e Codex, duas contas) em abas, lado a lado e grade | ✓ |
| Abrir no terminal do sistema (Terminal do Mac) | sim (único modo) | opção por sessão, perfil do Terminal (D-20) | 4 | script testado com `sh` real e valores hostis; XTerm real no Linux com a pasta e a conta certas; falta o Terminal do Mac e os perfis | ✱ |
| Personalizar o terminal do app (tema, fonte, tamanho) | não | 8 temas, fonte, tamanho, cursor (D-21) | 4 | teste de contraste do Alto contraste + app real (Meia-noite aplicado aos terminais abertos) | ✓ |
| Esconder o painel e ficar só com os terminais | não | painel de nova sessão recolhível, barra lateral recolhível e modo foco (D-21) | 4 | app real, botões e atalhos Ctrl+Shift+S / Ctrl+Shift+F com o terminal em foco; ⌘ falta no Mac | ✓ |
| Filtrar sessões | não | por agente, conta, projeto e só ativas, com "n de m" | 4 | `sessionFilter.test.ts` + app real ("1 de 2" por agente e por conta) | ✓ |
| Planejar (somente leitura) | sim | sim: Codex `--sandbox read-only`, Claude `--permission-mode plan` | 4 | teste de argumentos + prévia do comando no app real | ✓ |
| Permissões | fixas (`default` desatualizado) | lidas do `--help` (D-05) | 4 | teste com o `--help` 2.1.346 | ✓ |
| Abrir no diretório certo | sim | sim, caminho canônico | 4 | teste com pasta "Projeto com espaço & 'aspas'" | ✓ |
| Alternar agente com checkpoint | sim | sim, checkpoint no `DOCS/ANDAMENTO.md` no formato da v1 | 7 | `core/tests/projects.rs` + app real: checkpoint salvo, "Codex CLI → Claude Code" na lista, compactação (`evidencias/fase-7.md`) | ✓ |
| Revisão pelo outro agente | sim | sim, em modo de planejamento (só leitura) | 7 | teste de argumentos + app real: `claude --permission-mode plan -- Revise o checkpoint…` conferido em `/proc/<pid>/cmdline` | ✓ |

## Contas e login

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Ver situação do login | sim (texto) | por conta e por agente, com `claude auth status --json` e `codex login status` | 4 | `core/tests/agents.rs` (rodando na pasta da conta) + app real | ✓ |
| Entrar, com forma de entrar | sim: assinatura ou Console (Claude), navegador ou código de dispositivo (Codex) | as mesmas, mais SSO do Claude; flags conferidas no `--help` real (D-22) | 4 | teste das flags contra o `--help` guardado + app real (`claude auth login` e `codex login --device-auth` com a pasta da conta) | ✓ |
| Sair da conta | sim | sim, por conta | 4 | teste de argumentos + diálogo | ✓ |
| Trocar de conta | sair e entrar de novo (afetava as outras janelas) | contas lado a lado, cada uma na sua pasta (D-22); nada é deslogado | 4 | app real: Claude e Codex de duas contas abertos ao mesmo tempo, cada processo com a sua variável | ✓ |
| Aviso de variável que vale para todas as contas | sim (`api_environment_notice`) | sim, só pelo nome, seguindo a ordem de prioridade documentada | 4 | teste das variáveis, inclusive o par de federação | ✓ |
| RTK por conta | não | estado e ativação do hook na pasta da conta | 5 | `core/tests/rtk.rs` (todas as chamadas recebem a pasta) + `IntegrationsPage.test.tsx` | ✓ |
| Login completo e Chaves do macOS por pasta | — | pela própria CLI | 4 | falta o Mac (aqui a rede bloqueia os servidores de login) | ○ |

## RTK

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Identificar o RTK correto (`rtk gain`) | parcial | sim; nunca roda `init` em outro `rtk` | 5 | `core/tests/rtk.rs` (correto, "Type Kit", quebrado) + RTK real no app | ✓ |
| Instalar | `install.sh` da release ou Homebrew | Homebrew, winget ou Cargo no terminal do app; script oficial só para copiar | 5 | `rtk_setup` (comando escolhido pelo estado, nunca pela interface) + `cargo install` real no app, RTK 1.3.0 confirmado por `rtk gain`; Homebrew e winget por teste; falta o Mac | ✓ |
| Atualizar | sim | procurar atualização (tags oficiais por `git ls-remote`, só quando pedido) e atualizar pelo mesmo método | 5 | lista real de 540 tags; app real: "Up to date (1.3.0)" e `cargo install` respondendo "already installed" | ✓ |
| Remover o RTK | não | pelo mesmo método, só com o hook desligado nos dois agentes | 5 | teste do bloqueio + `cargo uninstall rtk` real no app: "Removed" conferido | ✓ |
| Ativar Codex / Claude com prévia | sim, sem backup | prévia + backup + autorização + `--show` | 5 | `core/tests/rtk.rs` + RTK real no app, com `HOME` temporário; saídas do 1.3.0 conferidas; falta o Mac | ✓ |
| Desativar individual | sim | sim, com backup e "Desfazer" | 5 | idem; "Desfazer" devolveu o `settings.json` idêntico ao original | ✓ |
| Verificação real do hook | busca de texto | `rtk init [--codex] --show` (D-17) | 5 | testes com as saídas reais: ativo, parcial (sem terminal) e desligado | ✓ |
| Economia e histórico | `rtk gain` | `rtk gain --all --format json` | 5 | JSON real guardado + valor real no app | ✓ |
| Falha do RTK não bloqueia agente | sim | sim: abrir sessão não depende do RTK | 5 | `rtk` quebrado é informado sem travar (`core/tests/rtk.rs`); o código de sessão não chama o RTK | ✓ |

## TokenEconomizer (novo)

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Conferir Python ≥ 3.10 | não | sim, na ordem do launcher oficial | 6 | `python_versions`; app real mostra 3.13.18 | ✓ |
| Clonar repositório oficial | não | sim, em `<dados>/integrations/TokenEconomizer`, só o remoto oficial | 6 | `only_a_clone_of_the_official_repository_is_used` (git real); clone do GitHub no app real | ✓ |
| Marketplace e plugin por agente e por conta | não | comandos oficiais de cada CLI, com a pasta da conta | 6 | `official_steps_for_each_agent`, `the_list_runs_in_the_account_folder`; app real: Claude na Padrão, Codex na Empresa B | ✓ |
| Orientar aprovação dos hooks | não | texto do README depois de instalar, sem aprovar sozinho | 6 | `TeRunDialog.test.tsx`; tela no app real | ✓ |
| Estado, versão, caminho, diagnóstico | não | lista de plugins do agente, `te doctor`, `te status --json` | 6 | saídas reais em `evidencias/te-2026-12-13/`; app real | ✓ |
| Aviso de versão não testada | não | faixa lida da tabela do README, sem bloquear | 6 | `tested_ranges_come_from_the_readme_table`; app real | ✓ |
| Procurar atualização e atualizar por agente | não | `git ls-remote` só quando pedido; `git pull --ff-only` (+ `codex plugin add`) | 6 | `official_steps_for_each_agent`; "Em dia (7993da5)" no app real | ✓ (atualização real fica para quando houver commit novo) |
| `toolprune refresh-catalog` (Claude) | não | pelo terminal, sem turno de modelo | 6 | app real: 36 ferramentas, `te doctor` "catalog present" | ✓ |
| Ativar / desativar mecanismos | não | `te config set` e leitura por `te config show` | 6 | `config_is_read_back_after_it_is_set`; app real | ✓ |
| Configuração por projeto ou global | não | sem `--global` (projeto) ou com `--global` | 6 | `TokenEconomizerPanel.test.tsx`; app real no projeto | ✓ |
| Micro-skills, tool pruning, loop guard | não | valores oficiais, marcando os que chamam modelo | 6 | `values_outside_the_official_lists_are_refused`, testes da tela | ✓ |
| Aplicar proposta e restaurar ferramentas | não | `te toolprune apply` / `restore`, conferidos pelo `te status` | 6 | `outcomes_come_from_the_state_read_again` | ✓ (no app real sem proposta: projeto novo) |
| Registro do plugin (custo, não economia) | não | `status --json`: sessões, tokens efetivos, gasto do plugin | 6 | `status_config_and_repos_from_real_output`; teste "never as money saved" | ✓ |
| Perfis Econômica / Equilibrada / Completa | não | chaves oficiais, prévia e confirmação lida de volta | 6 | `profiles`; app real: Econômica confirmada por `te config show` | ✓ |
| Separar das variáveis `TOKEN_OPTIMIZER_*` | — | nunca usadas pela integração | 6 | `te_calls_carry_only_the_account_folder` | ✓ |
| Desinstalar | não | `toolprune restore` nos repositórios listados, depois os comandos oficiais | 6 | `official_steps_for_each_agent`; app real: lista do Claude vazia, Codex da Empresa B intacto | ✓ |
| Hooks e Chaves no Mac | — | primeira sessão real com plugin | 6 | falta rodar no Mac | ○ |

## Projetos, contexto e Git

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Criar projeto, estrutura mínima ou organizada (layouts e idiomas da v1) | sim | sim, a escolha fica com o usuário; Git opcional começa em `main` (D-26) | 7 | `essential_project_has_the_shared_structure_and_never_overwrites`, `git_init_starts_on_main…`; app real: "Site do Hotel" organizada, árvore conferida | ✓ |
| Organizar projeto existente, guardando os originais em `DOCS/LEGADO/` | menu do terminal | sim, com prévia e autorização; nada é apagado (D-24) | 7 | testes de `organize`; app real: `loja` (10 mudanças) e `loja-v1b` (11), originais em `DOCS/LEGADO/organize-<data>/` | ✓ |
| Abrir existente, recentes, favoritos, busca | sim | sim, mais "Remover da lista" sem tocar na pasta | 7 | `ProjectsPage.test.tsx`; app real: abrir, favoritar, buscar, remover da lista | ✓ |
| Perfil por projeto | sim | sim (agente, modelo, esforço, modo, conta) | 7 | `keeps the agent just saved…`; app real: salvo em `projects.json` e mantido na tela (bug corrigido) | ✓ |
| AGENTS.md, CLAUDE.md, instruções compartilhadas | sim | um texto só no `AGENTS.md`, `CLAUDE.md` com `@AGENTS.md` (D-18), preservando conteúdo próprio | 7 | teste de não sobrescrita; arquivos conferidos no app real; falta uma sessão com login lendo as instruções (Mac) | ✱ |
| Pedidos prontos como skills do Codex e do Claude | não | sim (D-18, D-24) | 7 | formato das fontes oficiais conferido nos arquivos gerados; falta ver a lista `/skills` e `/` nas CLIs com login (Mac) | ✱ |
| Aviso de tamanho das instruções | não | 200 linhas / 32 KiB (D-18) | 7 | testes de `context`; app real: tamanho e tokens estimados por agente | ✓ |
| Continuar com um clique | não | pedido inicial lendo o andamento (D-18) | 7 | app real: `claude -- "Leia DOCS/ANDAMENTO.md…"` em `/root/p7/home/loja` (`/proc/<pid>/cmdline`) | ✓ |
| Modelos de projeto nos 10 idiomas | 3 idiomas | 10 idiomas (D-13, D-18) | 7 | teste por idioma em `projects.rs` (`Lang::ALL`) | ✓ |
| Auditoria do contexto | sim | sim | 7 | testes de `context`; app real: chave falsa achada em "AGENTS.md, linha 5" | ✓ |
| Biblioteca de pedidos | 21 pedidos | reescrita do zero nos 10 idiomas + favoritos + pedidos próprios + virar skill | 7 | `library.test.ts`, `LibraryPage.test.tsx`; app real: favorito, prompt próprio, skill em `loja`, sessão em modo Planejar | ✓ |
| Anexos | sim | sim, cópia sem sobrescrever | 7 | teste; app real: `briefing.txt` duas vezes virou `briefing.txt` e `briefing (2).txt`, idênticos ao original | ✓ |
| Checkpoints e histórico de andamento | sim | sim, mesmo formato | 7 | testes de `progress`; app real: arquivo da v1 lido e escrito, revisão pelo outro agente em modo Planejar | ✓ |
| Compactar checkpoints antigos | sim | sim | 7 | testes de `progress`; app real: 4 checkpoints, o mais antigo foi para `DOCS/LEGADO/ANDAMENTO-checkpoints-<data>.md` | ✓ |
| Backup ZIP seguro e restauração | sim | sim, regras reescritas cobrindo as categorias da v1 (D-25) e busca de credenciais no conteúdo (D-28) | 7 e 8 | `archive.rs` (links, `./`, `..`, credenciais, ZIPs hostis); app real: ZIP sem `node_modules`, `.env` e `.git`, restaurado idêntico (3 bugs corrigidos); Fase 8: 3 arquivos com chave falsa apontados com a linha e deixados fora (41 → 38 arquivos, `grep` no ZIP sem nenhuma chave) | ✓ |
| Status, diff, commits, branches | status | completo, só leitura (D-26) | 7 | `git_worktrees.rs`; app real: 38 mudanças iguais ao `git status`, diff colorido | ✓ |
| Worktrees por agente, sessões paralelas | sim | sim (D-09, D-26) | 7 | `git_worktrees.rs`; app real: criar, `git worktree list`, limpar entrada obsoleta | ✓ |
| Comparar alterações entre worktrees | não | `git diff A...B`, só leitura | 7 | teste; app real: 2 arquivos do commit do worktree | ✓ |
| Proteção contra remover alterações | sim | sim; arquivos ignorados confirmados pelo nome (D-26) | 7 | worktree sujo recusado, `.env` ignorado depois da confirmação recusado; app real: removido com `node_modules/` confirmado, branch mantida | ✓ |
| Nunca mesclar automaticamente | sim | sim | 7 | revisão de código: nenhum `merge`, `commit` ou `push` no backend | ✓ |

## Painel, diagnóstico e configurações

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Visão geral com estado real | parcial | sim, com horário de cada verificação | 8 | `Overview.test.tsx` (só valores do backend; "não verificado" quando falha); app real com "Verificado às" e "Verificar de novo" | ✓ |
| Atualizações disponíveis | app | app, CLIs, RTK, TokenEconomizer | 5, 6 e 8 | `releases.rs` com as tags reais; app real: Codex 0.177.4, Claude Code 2.1.347 e app 1.0.0 lidos do GitHub e "Em dia"; `claude update` real no terminal do app (falhou pelo bloqueio de rede deste ambiente, e a tela disse isso). RTK e TokenEconomizer nas Fases 5 e 6 | ✓ |
| Diagnóstico exportável sanitizado | sim | sim, Markdown em inglês sem segredos, e-mails nem pasta pessoal (D-28) | 8 | testes de `sanitize` e `render_report`; app real: o `codex doctor` cru tinha `/root/p7/home/.codex`, o arquivo salvo tem `~/.codex`; "Copiar" e "Salvar como…" | ✓ |
| Tema claro, escuro e preto, cor de destaque, atalhos, acessibilidade, aparência macOS 27 (D-19, D-21, D-28) | parcial | sim | 3, 4 e 8 | temas, cor de destaque, ⌘/Ctrl+1–8, "Aumentar contraste", paleta de comandos e Configurações testados no app real; `contrast.test.ts` (4,5:1 em todo texto, nos 3 temas); Tab preso nos diálogos; falta conferir ⌘K e ⌘, no Mac do dono | ✱ |
| Idiomas da interface | pt-BR, en, es | 10 idiomas, inglês por padrão, "Automático" pelo sistema | 3 | paridade de chaves e marcadores (`i18n.test.ts`); revisão nativa pendente | ✓ |
| Sobre: autoria, site e doação | "Desenvolvido por Anglerson" e "Pague um café" nas configurações | seção Sobre em Configurações; os endereços ficam fixos no backend e a interface só nomeia o link | 8 | `SettingsPage.test.tsx`, `links.rs` + app real: os dois botões entregaram `https://anglerson.com.br` e `https://pixgg.com/Anglerson` ao `xdg-open` | ✓ |
| Statusline do Claude | terminal | fora do escopo inicial | — | — | ○ |

## Migração, testes e entrega

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Importar recentes, favoritos, preferências, biblioteca, andamento | — | lendo `STATE_DIR`, `desktop.json` e `UserDefaults` `dev.anglerson.assistente-ia` (D-29); a biblioteca da v1 não tinha pedidos da pessoa e o andamento fica no projeto | 9 | `core/tests/migration.rs` (15 testes, formatos copiados de uma execução real da v1, `defaults export` simulado); app real com o estado gravado pela própria v1: 3 projetos, 2 favoritos, 2 perfis, pasta e idioma; falta o Mac do dono | ✱ |
| Prévia da migração | — | sim | 9 | `ImportDialog.test.tsx` (5 testes); app real: prévia, pasta sumida desmarcada, importar de novo sem efeito | ✓ |
| Nunca migrar credenciais e sessões | — | lista fixa de arquivos lidos, nada mais aberto | 9 | teste com `auth.json` e `.env` na pasta da v1: nada sai; valor com cara de chave descartado; app real com os mesmos arquivos | ✓ |
| CI macOS, Windows, Linux | sim (v1) | sim (v2), `.github/workflows/ci.yml` | 3 em diante | escrito e validado; só roda no GitHub depois do push autorizado | ✱ |
| Empacotamento e publicação | rascunho de release | rascunho de release; publicação só com autorização | 10 | `release.yml` e a v1.0.0 publicados pelo dono em 14/12/2026; as Fases 7–10 estão prontas no código, ainda em 1.0.0 por decisão do dono (15/12/2026), com o CHANGELOG em "Unreleased", README e capturas (`docs/evidencias/fase-10.md`); `versions.test.ts` confere a versão nos 7 lugares; falta escolher o número e publicar | ✱ |
| Substituir a `main`, apagar backup, releases e tags da v1 | — | decisão D-15 | 10 | feito pelo dono no repositório renomeado: `git ls-remote` em 15/12/2026 mostra só `main` (b9151a0) e a tag `v1.0.0` | ✓ |
