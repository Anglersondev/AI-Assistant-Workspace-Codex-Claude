# Fase 7 · Projetos, Git, worktrees e biblioteca no app real

Data: 14/12/2026. Ambiente: Linux (Xvfb 1280×820), build de depuração, interface pelo Vite, idioma Português (Brasil). Claude Code 2.1.347 instalado e sem login; Codex não instalado (o app avisa "Codex CLI não está instalado"); Git 2.43.0.

Nada tocou a configuração real: `HOME=/root/p7/home`, `AIW_DATA_DIR=/root/p7/data`. Projeto de teste `~/loja`: um projeto da v1 (`INSTRUCOES/PROJETO.md`, `PROMPTS/`, `AGENTS.md` com uma chave falsa `sk-ant-FAKE…`), `package.json`, `node_modules/`, `.env` e Git com um commit em `main`.

## O que foi feito na tela e como foi conferido fora do app

| Passo na tela | Resultado mostrado | Conferido por fora |
|---|---|---|
| Projetos › Abrir `~/loja` | Aviso de estrutura da v1; Node.js e React detectados com `npm run build/dev` e `npm test` | — |
| Organizar | Prévia com 10 mudanças (reescrever `AGENTS.md` e `CLAUDE.md`, 6 skills, mover `INSTRUCOES/PROJETO.md` e `PROMPTS`). "Pronto: 10 mudanças feitas" | `AGENTS.md` com as instruções da v1 e "Notas mantidas"; `CLAUDE.md` = `@AGENTS.md` + seção do Claude; skills nas duas pastas, com `allow_implicit_invocation: false` e `disable-model-invocation: true`; originais e `LEIA-ME.txt` em `DOCS/LEGADO/organize-20261214-225831/` |
| — | **Bug achado:** as skills migradas diziam "Leia INSTRUCOES/PROJETO.md", arquivo que a organização move. Corrigido (D-24) | Projeto `loja-v1b` montado com os originais guardados e organizado pelo app corrigido: 11 mudanças; `grep` não acha mais o caminho antigo; `comece-aqui` diz "Leia AGENTS.md e faça a tarefa (versão editada)" |
| Contexto | Codex 239 bytes de 32 KiB (~60 tokens), Claude 405 bytes; achado de segredo "AGENTS.md, linha 5" | — |
| Andamento › Salvar checkpoint | "Checkpoint salvo em DOCS/ANDAMENTO.md"; a lista mostra data local e "Codex CLI → Claude Code" | Seções do checkpoint no arquivo, no formato da v1 |
| Salvar e pedir revisão ao Claude Code | Sessão aberta no terminal do app | `/proc/<pid>/cmdline`: `claude --permission-mode plan -- Revise o checkpoint mais recente…`, pasta `~/loja` |
| Compactar (4 checkpoints) | "Checkpoints antigos movidos para DOCS/LEGADO/ANDAMENTO-checkpoints-…" | 3 checkpoints no arquivo; o mais antigo no arquivo de legado |
| Git | `main`, sem upstream, 38 mudanças com palavras ("Modificado", "Apagado", "Novo"), diff colorido, branches e commits | `git status --porcelain -uall`: 38 linhas; nome com "Ç" mostrado certo |
| Arquivos › Adicionar `briefing.txt` duas vezes | `ANEXOS/briefing.txt`, depois `ANEXOS/briefing (2).txt` | `cmp` igual ao original; nada substituído |
| Revisar backup › Salvar ZIP | 36 arquivos, 4,5 kB; deixados de fora `.env`, `.git`, `node_modules` | `unzip -l`: 65 entradas, nenhum `node_modules`, `.env` ou `.git/`; `unzip -t` sem erros |
| ZIP › Restaurar em `~/Restaurados` | **Bug achado:** o projeto ficava em `loja-<data>/loja/` e o app abria a pasta de fora, sem instruções. Corrigido (D-25): a prévia diz "O projeto está na pasta loja do ZIP; o conteúdo dela vai direto para a pasta nova" | `diff -r` com o original: idêntico fora dos itens excluídos; pasta `drwxr-xr-x` (antes `drwx------`) |
| ZIP com o nome digitado errado | **Bug achado:** "No such file or directory" sem caminho. Agora: "Este ZIP não foi encontrado: <caminho>" | teste `a_missing_zip_names_the_path` |
| Remover da lista (projeto restaurado errado) | "Só a entrada desta lista é removida" | Pasta continua no disco; `projects.json` sem a entrada |
| Novo projeto "Site do Hotel", Organizada, pt-BR, Git | Árvore prevista na tela antes de criar | `ANEXOS/`, `CODIGO/`, `DOCS/LEGADO/`, `README.md`, `.gitignore` com `DOCS/LEGADO/`; **achado:** a branch era `master` (padrão do Git 2.43). Agora `main`, a menos que `init.defaultBranch` esteja configurado (D-26) |
| Worktrees › "Site do Hotel" (sem commits) | Antes: erro só depois de clicar Criar. Agora o aviso vem antes e "Criar" fica desligado | — |
| Worktrees › `loja`, Codex, tarefa "Cupom Validade" | Nome virou `cupom-validade`; aviso de que 40 mudanças sem commit não vão para o worktree | `git worktree list`: `loja-codex-cupom-validade` em `aiw/codex-cupom-validade` |
| Comparar (após um commit no worktree) | `main...aiw/codex-cupom-validade`: `cupom.ts` e `index.html` | — |
| Badge com 1 mudança | **Achado:** "1 mudanças". Agora plural pelas regras do idioma (D-27): "1 mudança" | `i18n.test.ts` confere todos os blocos de plural nos 10 idiomas |
| Remover worktree com `node_modules/` | Antes: impossível (qualquer arquivo ignorado bloqueava). Agora a confirmação lista `node_modules/` e remove | Pasta apagada; branch `aiw/codex-cupom-validade` mantida |
| Limpar entradas obsoletas (pasta apagada por fora) | Prévia do `git worktree prune --dry-run`, depois "Entradas obsoletas removidas" | `git worktree list` só com a pasta principal; branch mantida |
| Biblioteca | 21 prompts em português; favorito; prompt próprio "Revisar reservas" | `library.json` com o favorito e o prompt |
| Adicionar como skill em `loja` | Os 3 arquivos criados | Conteúdo dos dois `SKILL.md` e do `openai.yaml` conferido |
| Usar numa sessão | Codex: aviso "não está instalado" e botão desligado; o modo Planejar só aparece quando a CLI o lista. Claude + Planejar abre a sessão | `/proc/<pid>/cmdline`: `claude --permission-mode plan -- Confira o fluxo de reservas…`, pasta `Site do Hotel` |
| Projetos › favoritar e buscar | Grupo "Favoritos"; busca por "hotel" | — |
| Salvar como padrão deste projeto (Claude Code) | **Bug achado:** salvo, mas a tela voltava para o Codex. Corrigido: a lista é lida de novo antes de recarregar a aba | `projects.json`: `"agent": "claude"`; teste `keeps the agent just saved…` falha sem a correção |
| Continuar de onde parou (Claude) | Sessão aberta | `/proc/<pid>/cmdline`: `claude -- Leia DOCS/ANDAMENTO.md, incluindo o checkpoint mais recente…` |

Outros ajustes vistos nas capturas: ligaduras da fonte transformavam `<!--` em setas no diff (desligadas em texto de código); títulos de arquivo e de branch não ficam mais em maiúsculas; o texto do backup diz que o histórico do Git fica de fora; o título da janela "Adicionar a um projeto como skill" sem reticências.

## Capturas

Em `previas/`: `fase7-organizar-previa.png`, `fase7-organizar-v1b.png`, `fase7-contexto.png`, `fase7-andamento.png`, `fase7-revisao-claude.png`, `fase7-compactar.png`, `fase7-git.png`, `fase7-git-diff.png`, `fase7-backup-previa.png`, `fase7-backup-salvo.png`, `fase7-restaurar-previa.png`, `fase7-restaurado.png`, `fase7-novo-projeto.png`, `fase7-worktree-sem-commit.png`, `fase7-worktree-comparar.png`, `fase7-worktree-remover.png`, `fase7-worktree-limpar.png`, `fase7-biblioteca-favorito.png`, `fase7-biblioteca-skill.png`, `fase7-biblioteca-sessao.png`, `fase7-padrao-projeto.png`.

## Testes automáticos

- Rust: `cargo fmt --check` e `cargo clippy --all-targets --workspace -D warnings` limpos; `cargo test --workspace`: 148 testes.
- Interface: `tsc --noEmit`; `vitest`: 26 arquivos, 152 testes; `npm run build` (pacote principal 355 KB, gzip 110; cada tela nova é um arquivo à parte).

## Falta verificar

- No Mac, com login: uma sessão lendo o `AGENTS.md` pelo `CLAUDE.md`, e as skills aparecendo em `/` (Claude) e `$`/`/skills` (Codex).
- Codex instalado: sessões, modo Planejar (`--sandbox read-only`) e worktree aberto no Codex.
