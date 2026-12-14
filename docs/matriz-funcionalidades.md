# Matriz de funcionalidades: v1 → v2

Cada linha diz o que a v1 faz, o que a v2 vai fazer, em que fase entra e como será provado. "Pronto" só é marcado com o teste citado passando e, quando a função depende de interface ou de CLI real, com a verificação manual registrada em `docs/evidencias/`.

Legenda de estado: ○ planejado · ✱ em andamento · ✓ pronto e verificado.

## Agentes

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Detectar Codex e Claude, versão e caminho | sim | sim, com caminho absoluto usado | 3–4 | CLI simulada (`core/tests/tools.rs`) + app real no Linux (`evidencias/fase-4.md`); falta o Mac do dono | ✱ |
| Verificar login | texto | `codex login status`, `claude auth status --json` | 4 | testes com as saídas reais (deslogado) e simuladas (logado, erro); chave de API nunca exibida; app real mostrou "Signed out" para os dois; falta "logado" no Mac | ✱ |
| Diagnóstico do agente | não | `codex doctor --json`, `claude doctor` | 8 | CLI simulada | ○ |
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
| Alternar agente com checkpoint | sim | sim | 7 | teste de checkpoint | ○ |
| Revisão pelo outro agente | sim | sim | 7 | teste de argumentos | ○ |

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
| Criar projeto, estrutura mínima ou organizada (layouts e idiomas da v1) | sim | sim, a escolha fica com o usuário | 7 | árvore criada comparada com a v1 | ○ |
| Organizar projeto existente, guardando os originais em `DOCS/LEGADO/` | menu do terminal | sim, com prévia e autorização; nada é apagado | 7 | pasta temporária; originais guardados idênticos | ○ |
| Abrir existente, recentes, favoritos, busca | sim | sim | 7 | teste do registro | ○ |
| Perfil por projeto | sim | sim | 7 | teste | ○ |
| AGENTS.md, CLAUDE.md, instruções compartilhadas | sim | um texto só no `AGENTS.md`, `CLAUDE.md` com `@AGENTS.md` (D-18), preservando conteúdo próprio | 7 | teste de não sobrescrita; sessão real lendo as instruções | ○ |
| Pedidos prontos como skills do Codex e do Claude | não | sim (D-18) | 7 | skill listada por `/skills` e `/` nas CLIs reais | ○ |
| Aviso de tamanho das instruções | não | 200 linhas / 32 KiB (D-18) | 7 | teste | ○ |
| Continuar com um clique | não | pedido inicial lendo o andamento (D-18) | 7 | sessão real | ○ |
| Modelos de projeto nos 10 idiomas | 3 idiomas | 10 idiomas (D-13, D-18) | 7 | teste de completude por idioma | ○ |
| Auditoria do contexto | sim | sim | 7 | mesmos casos da v1 | ○ |
| Biblioteca de pedidos | 21 pedidos | reescrita do zero nos 10 idiomas + favoritos + pedidos próprios | 7 | teste de completude por idioma | ○ |
| Anexos | sim | sim, cópia sem sobrescrever | 7 | teste | ○ |
| Checkpoints e histórico de andamento | sim | sim, mesmo formato | 7 | arquivo da v1 lido e escrito | ○ |
| Compactar checkpoints antigos | sim | sim | 7 | mesmos casos da v1 | ○ |
| Backup ZIP seguro e restauração | sim | sim, regras reescritas cobrindo as categorias da v1 | 7 | casos de links, `./`, `..`, credenciais | ○ |
| Status, diff, commits, branches | status | completo, só leitura onde possível | 7 | repositório Git temporário | ○ |
| Worktrees por agente, sessões paralelas | sim | sim (D-09) | 7 | repositório temporário | ○ |
| Comparar alterações entre worktrees | não | `git diff A...B`, só leitura | 7 | teste | ○ |
| Proteção contra remover alterações | sim | sim | 7 | worktree sujo recusado | ○ |
| Nunca mesclar automaticamente | sim | sim | 7 | revisão de código: nenhum `merge` | ○ |

## Painel, diagnóstico e configurações

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Visão geral com estado real | parcial | sim, com horário de cada verificação | 8 | sem dados fictícios: teste de "não verificado" | ○ |
| Atualizações disponíveis | app | app, CLIs, RTK, TokenEconomizer | 8 | simulado | ○ |
| Diagnóstico exportável sanitizado | sim | sim | 8 | teste de sanitização | ○ |
| Tema claro, escuro e preto, cor de destaque, atalhos, acessibilidade, aparência macOS 27 (D-19, D-21) | parcial | sim | 3, 4 e 8 | temas, cor de destaque, ⌘/Ctrl+1–8 e "Aumentar contraste" feitos e testados no app real; paleta de ações e revisão de acessibilidade na Fase 8 | ✱ |
| Idiomas da interface | pt-BR, en, es | 10 idiomas, inglês por padrão, "Automático" pelo sistema | 3 | paridade de chaves e marcadores (`i18n.test.ts`); revisão nativa pendente | ✓ |
| Sobre: autoria, site e doação | "Desenvolvido por Anglerson" e "Pague um café" nas configurações | seção Sobre em Configurações; os endereços ficam fixos no backend e a interface só nomeia o link | 8 | `SettingsPage.test.tsx`, `links.rs` + app real: os dois botões entregaram `https://anglerson.com.br` e `https://pixgg.com/Anglerson` ao `xdg-open` | ✓ |
| Statusline do Claude | terminal | fora do escopo inicial | — | — | ○ |

## Migração, testes e entrega

| Funcionalidade | v1 | v2 | Fase | Prova | Estado |
|---|---|---|---|---|---|
| Importar recentes, favoritos, preferências, biblioteca, andamento | — | lendo `STATE_DIR`, `desktop.json` e `UserDefaults` `dev.anglerson.assistente-ia` | 9 | cópias de teste dos três formatos | ○ |
| Prévia da migração | — | sim | 9 | teste | ○ |
| Nunca migrar credenciais e sessões | — | lista de bloqueio | 9 | teste | ○ |
| CI macOS, Windows, Linux | sim (v1) | sim (v2), `.github/workflows/ci.yml` | 3 em diante | escrito e validado; só roda no GitHub depois do push autorizado | ✱ |
| Empacotamento e publicação | rascunho de release | rascunho de release; publicação só com autorização | 10 | — | ○ |
| Substituir a `main`, apagar backup, releases e tags da v1 | — | decisão D-15 | 10 | confirmação antes de executar | ○ |
