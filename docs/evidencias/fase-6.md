# Fase 6 · TokenEconomizer no app real

Data: 13/12/2026. Ambiente: Linux (Xvfb 1280×820), build de depuração, interface pelo Vite. TokenEconomizer `main` 7993da5, Claude Code 2.1.346, Codex 0.177.4, Python 3.13.18.

Nada tocou a configuração real: `HOME=/root/te7/home`, `AIW_DATA_DIR=/root/te7/data`, projeto de teste `~/proj` (repositório Git com dois commits). Conta "Empresa B" com `~/.claude-empresa-b` e `~/.codex-empresa-b`, que não existiam no início.

## O que foi feito na tela e como foi conferido fora do app

| Passo na tela | Resultado mostrado | Conferido por fora |
|---|---|---|
| Abrir Integrações | Python 3.13.18; cópia oficial "ainda não baixada"; Claude e Codex "Não instalado" | — |
| Claude Code, conta Padrão, Instalar | 3 passos: `git clone` do GitHub, `claude plugin marketplace add`, `claude plugin install`. "Instalado: o Claude Code lista o TokenEconomizer 0.1.0, ligado." | `claude plugin list --json`: `tokeneconomizer@tokeneconomizer` 0.1.0, `readFromFolder` no clone do app; `git remote get-url origin` = `https://github.com/microsoft/TokenEconomizer.git`, commit 7993da5; `~/.claude-empresa-b` não foi criada |
| Conta Empresa B | **Bug achado:** Codex "Não foi possível ler a lista de plugins" (`CODEX_HOME points to …, but that path does not exist`). Corrigido (D-23) e app reiniciado: os dois agentes "Não instalado" | — |
| Codex, conta Empresa B, Instalar | Ao abrir a janela, a pasta ainda não existia. 2 passos com `CODEX_HOME='…/.codex-empresa-b'`. "Instalado: o Codex lista o TokenEconomizer 0.1.0, ligado." | `codex plugin list --json` com `CODEX_HOME` da Empresa B: instalado; sem a variável (`~/.codex`): lista vazia; pasta criada com `drwx------` |
| Claude, Registrar catálogo | `te --host claude toolprune refresh-catalog`: "36 tools recorded". "Catálogo registrado: o te doctor informa que está presente." O aviso de catálogo sumiu do painel | — |
| Escolher pasta `~/proj` | Sessões 0, custo 0, gasto do plugin 0 · 0%, com a nota "não mede economia"; valores off / auto / nudge marcados como "Personalizado" | — |
| Rolar até o fim | **Bug achado:** a janela inteira subia ~87 px (rótulo `sr-only` fora de um contêiner posicionado). Corrigido no `<main>`; rolando de novo, a janela fica no lugar | — |
| Perfil Econômica, Aplicar (este projeto) | "Confirmado pelo te config show: microskills=envfacts · toolprune=propose · loopguard=off"; o aviso "chama um modelo" some | `te --cwd ~/proj config show`: envfacts / propose / off |
| Procurar atualização | "Em dia (7993da5)" (`git ls-remote` real) | — |
| Claude, conta Padrão, Remover | 2 passos (nenhum repositório com ferramentas removidas, então sem `toolprune restore`). "Removido: a lista de plugins do Claude Code não mostra mais o TokenEconomizer." | `claude plugin list --json` = `[]`; `marketplace list` só com o diretório da Anthropic; `~/.tokeneconomizer` e o clone continuam; Codex da Empresa B continua instalado |

## Capturas

Em `previas/`: `fase6-painel-inicial.png`, `fase6-instalar-claude.png`, `fase6-painel.png`, `fase6-instalar-codex-empresa-b.png`, `fase6-catalogo.png`, `fase6-projeto.png`, `fase6-perfil-economica.png`, `fase6-remover-claude.png`.

## Testes automáticos

- Rust: `cargo fmt`, `cargo clippy -D warnings` limpos; `cargo test --workspace`.
- Interface: `tsc --noEmit`; `vitest` (painel e janela de passos: estado por agente, conta, pasta não oficial, registro como custo e nunca dinheiro, perfil confirmado pela leitura de volta, valores que chamam modelo, proposta aplicada pelo comando oficial, passos em ordem, parada no passo que falha, plano recusado traduzido, plano descartado ao cancelar).
- Também corrigido: um teste do RTK que falhava às vezes (1 em 6) porque a ferramenta falsa gravava a linha e a quebra de linha em duas escritas, e duas chamadas em paralelo se misturavam.

## Falta verificar

- No Mac: primeira sessão com o plugin (aprovar hooks no Claude e no Codex), `/tokeneconomizer:status`, item das Chaves por conta.
- Atualização com um commit novo de verdade no repositório oficial.
- Aplicar proposta e restaurar ferramentas com dados reais (exige várias sessões no projeto).
