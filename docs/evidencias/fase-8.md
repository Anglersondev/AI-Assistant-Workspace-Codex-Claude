# Fase 8 · Diagnóstico, atualizações, Configurações e paleta no app real

Data: 15/12/2026. Ambiente: Linux (Ubuntu 24.04.5 LTS, Xvfb 1440×900), build de depuração, interface pelo Vite, idioma Português (Brasil). Codex CLI 0.177.4 (instalado pelo npm numa pasta temporária), Claude Code 2.1.347, os dois sem login; Git 2.43.0; Python 3.13.18; RTK não instalado. A rede deste ambiente bloqueia `chatgpt.com`, `api.openai.com` e `downloads.claude.ai`; o GitHub é permitido.

Nada tocou a configuração real: `HOME=/root/p7/home`, `AIW_DATA_DIR=/root/p7/data`.

## O que foi feito na tela e como foi conferido fora do app

| Passo na tela | Resultado mostrado | Conferido por fora |
|---|---|---|
| Diagnóstico | Ubuntu 24.04.5 LTS, x86_64, versão 1.0.0, pasta de dados e a tabela de ferramentas com versão e caminho | `codex --version`, `claude --version`, `/etc/os-release` |
| Procurar atualizações | Codex "Instalada: 0.177.4 · Mais recente: 0.177.4", Claude Code 2.1.347 / 2.1.347, app 1.0.0 / 1.0.0, todos "Em dia" | `git ls-remote --tags --refs` nos três repositórios: maiores tags exatas `rust-v0.177.4`, `v2.1.347`, `v1.0.0` |
| Atualizar Claude Code | `claude update` real no terminal do diálogo; "O comando não deu certo (código de saída 1). O app não vê nenhuma mudança." | A saída mostra o download bloqueado pela rede deste ambiente; a versão continuou 2.1.347 |
| Verificar Codex CLI | "Algumas verificações falharam": 2 problemas (`auth.credentials`, `network.provider_reachability`), 2 avisos, "17 verificações passaram" (dobradas) | `codex doctor --json` direto: `overallStatus: fail`, 21 verificações, as mesmas 2 falhas |
| Verificar Claude Code | "5 avisos" e o texto completo | `claude doctor` direto: "5 warnings found" |
| Gerar relatório… | Markdown em inglês com sistema, ferramentas, as duas verificações e "Errors seen in the app this session: None." | — |
| Copiar | "Copiado." | — |
| Salvar como… `/tmp/p8/relatorio-salvo.md` | "Salvo em /tmp/p8/relatorio-salvo.md" | Arquivo de 110 linhas. O `codex doctor` cru tem `/root/p7/home/.codex`; o arquivo tem `~/.codex/auth.json` e nenhum `/root/p7/home`. Os únicos `@` são nomes de pacotes npm |
| Configurações | Aparência, Terminal, Atalhos, Privacidade e dados, Sobre | — |
| Tema Escuro e cor Azul | Toda a interface muda na hora | — |
| Redefinir preferências da interface › Redefinir | Tema Sistema, cor verde e idioma inglês (o padrão da primeira abertura) | Depois, Projetos mostrou a mesma lista de antes (favorito e recentes) |
| Ctrl+Shift+P, "diag", Enter | A paleta filtra para "Diagnóstico" e a página abre | — |
| Ctrl+Shift+P, "loja" | Três projetos recentes com o caminho | — |
| Ctrl+Shift+P, "portug", Enter | Idioma volta a Português (Brasil) | — |
| Projetos › `loja` › Arquivos › Revisar backup (com `src/config-teste.js` contendo uma chave falsa na linha 3) | "3 arquivos que iriam para o ZIP parecem ter uma senha, chave ou token": `AGENTS.md, linha 5`, `DOCS/LEGADO/…/PROJETO.md, linha 5`, `src/config-teste.js, linha 3`; "Deixar esses arquivos fora do ZIP" marcado | As três linhas têm as chaves falsas de teste (`sk-ant-FAKE…`, `sk-proj-TESTEFALSO…`) |
| Salvar ZIP… `/tmp/p8/loja-backup.zip` | "Backup salvo: 38 arquivos" (a prévia tinha 41) | `unzip` e `grep -rlE "sk-(ant\|proj)-"`: nenhuma chave no ZIP; a cópia de `AGENTS.md` sem chave em `DOCS/LEGADO/` foi incluída |

## Achados no app real e corrigidos

1. **"Neste app" quebrava em duas linhas** no seletor "Abrir novas sessões em". Os botões de escolha agora não quebram o texto.
2. **Anel de foco duplo.** O anel geral de `:focus-visible` estava fora das camadas do Tailwind e vencia o `focus:outline-none` dos campos, que já mostram o foco pela borda; na paleta aparecia um contorno cortado. Foi para `@layer base` (D-28).
3. **A paleta ocupava a altura máxima** mesmo com um resultado só. Agora encolhe para o tamanho da lista.
4. **O botão de busca da barra cortava o texto longo** ("Digite uma página, uma ação …"). Agora diz "Buscar…" e tem o nome acessível "Paleta de comandos".

## Verificações automáticas

- `cargo fmt --all --check` e `cargo clippy --workspace --all-targets -- -D warnings`: sem avisos no Linux e com `--target x86_64-pc-windows-msvc`; o núcleo também com `--target aarch64-apple-darwin`. O app inteiro para macOS não compila aqui (o `objc` precisa do compilador da Apple).
- `cargo test --workspace`: 170 testes passaram.
- `tsc --noEmit`: sem erros. `vitest run`: 173 testes em 30 arquivos passaram.
- `npm run build`: pacote inicial 366,4 kB (113,2 kB com gzip); Configurações 7,3 kB, Diagnóstico 15,6 kB e a paleta 6,1 kB carregam só quando abertos.
- A verificação do CI que proíbe chamar um shell no backend passou.

## O que falta

- Conferir ⌘K e ⌘, no Mac do dono.
- Uma atualização real do Codex ou do Claude Code até o fim: aqui a rede bloqueia os downloads.
- O resultado do `codex doctor` com login feito.

Capturas: `previas/fase8-*.png`.
