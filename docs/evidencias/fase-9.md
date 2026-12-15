# Fase 9 · Importar da versão 1 no app real

Data: 15/12/2026. Ambiente: Linux (Xvfb 1440×900), build de depuração, interface pelo Vite. Nada tocou a configuração real: `HOME=/root/p9/home`, `AIW_DATA_DIR=/root/p9/data`, app novo sem dados (primeira abertura, em inglês).

## Os dados da v1 foram gravados pela própria v1

O código da v1 (branch local `backup/v1-pre-v2`) foi extraído e usado para criar o estado, sem escrever nenhum arquivo à mão:

| Comando da v1 | O que gravou |
|---|---|
| `ASSISTENTE-IA-MAC.command --app select <pasta>` para `antigo`, `Café & Cia`, `blog`, `loja` | `recents`, `current` e `projects/<sha256>/path` |
| `--app profile-save …/loja claude planejar "" high` | `tool`, `claude.model`, `claude.effort`, `claude.mode` |
| `--app select-agent …/blog codex` | `tool` |
| Python `desktop/core.py`: `State.toggle_favorite` (loja, Café & Cia), `set_parent`, `set_value("language", "pt-BR")`, `set_value("avoid_overlap", True)`, `save_profile(blog, "codex", "", True)` | `desktop.json` e `codex.mode` |

Com `ASSISTENTE_PLATFORM=Linux` a v1 usa `~/.local/state/assistente-ia`. O nome da pasta de cada projeto confere com `printf '%s' <caminho> | sha256sum` (teste `preference_folders_are_named_as_version_1_named_them`).

Depois, na mesma pasta: a pasta `antigo` apagada, um `usage/claude-123.txt`, um `rtk-off-codex` e dois arquivos que **não podem** ser lidos: `auth.json` com `sk-proj-…` e `.env` com `sk-ant-…`.

## O que foi feito na tela

| Passo | Resultado | Conferido por fora |
|---|---|---|
| Abrir o app | Visão geral com o aviso "Data from version 1 was found on this computer" e "Review and import…" / "Not now" | — |
| Review and import… | blog (Codex CLI · Plan), loja (Favorite · Claude Code · Plan · Effort: high), Café & Cia (Favorite), antigo desmarcado e desligado: "The folder no longer exists". Pasta `/root/p9/home/Projetos` e idioma Português (Brasil) marcados | Mesmos valores dos arquivos da v1 |
| Not imported | Uso de tokens (1 arquivo), RTK (1), outras opções (1). Nada sobre `auth.json` ou `.env` | — |
| Import | Interface muda para português; "3 projetos adicionados, 2 favoritos novos, 2 projetos receberam o agente e o modelo, Pasta dos projetos novos, Idioma da interface"; o aviso some; Projetos recentes da Visão geral atualizados | `projects.json`: 3 entradas com `favorite` e `profile` certos, horários em ordem decrescente |
| Ver projetos | loja e Café & Cia em Favoritos, blog em Recentes; loja abre com Claude Code, esforço high e Planejar | — |
| Novo | "Criar dentro de" já vem com `/root/p9/home/Projetos` | — |
| Configurações › Versão anterior › Revisar… › Importar | Pasta e idioma desmarcados (o app novo já tem os seus); "3 projetos já estavam na lista" | `projects.json` sem mudança de conteúdo |
| — | Os arquivos da v1 continuam iguais | `diff -r` com a cópia de antes: só os arquivos extras criados para o teste |

## Verificações automáticas

- `core/tests/migration.rs`: 15 testes. Incluem os três lugares de cada sistema, links não seguidos, credenciais ao lado nunca lidas, valor com cara de chave descartado, modelo com `;` descartado, preferências do Mac em XML (com `&amp;`, `&#233;` e uma lista aninhada), `defaults export` por um programa simulado, a recusa quando a lista muda depois da prévia e o limite de 20 recentes.
- `ImportDialog.test.tsx`: 5 testes; `preferences.test.ts`: 3 novos.
- `cargo test --workspace`: 185 testes passaram. `vitest run`: 181 testes em 31 arquivos passaram. `tsc`, `cargo fmt --check`, `cargo clippy -D warnings` (Linux e Windows; o núcleo também para macOS) e a verificação do CI sem shell no backend: sem erros.
- `npm run build`: o pacote inicial foi de 366,4 kB para 371,1 kB (114,6 kB com gzip), por causa dos textos em inglês e do aviso; a tela de importação (7 kB) carrega só quando aberta.

## O que falta

- Ler as preferências reais do app do Mac (`defaults export`) num Mac. Aqui o formato foi testado com um XML no padrão da Apple e com um `defaults` simulado.
- Testar com a pasta da v1 no Windows (`%LOCALAPPDATA%\Assistente IA`).

Capturas: `previas/fase9-*.png`.
