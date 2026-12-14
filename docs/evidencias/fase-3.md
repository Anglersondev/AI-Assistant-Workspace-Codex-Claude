# Evidências da Fase 3

Data: 13/12/2026. Ambiente: Linux x86_64 (Ubuntu 24.04), Rust 1.97.0, Node.js 22.23.5, WebKitGTK 2.52.6.

| Verificação | Comando (em `apps/desktop`) | Resultado |
|---|---|---|
| Tipos da interface | `npm run typecheck` | sem erros |
| Testes da interface | `npm test` | 3 arquivos, 17 testes, todos passaram |
| Build da interface | `npm run build` | `dist/` gerado (JS 248 kB, 78 kB gzip) |
| Formatação Rust | `cargo fmt --all --check` (em `src-tauri`) | sem diferenças |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` | sem avisos |
| Testes Rust | `cargo test --workspace --locked` | 17 testes, todos passaram |
| App compilado | `npx tauri build --debug --no-bundle` | binário gerado |
| App aberto | binário em Xvfb 1280×820, com Codex 0.177.4 e Claude Code 2.1.346 instalados num diretório temporário | a Visão geral mostrou as versões e caminhos reais, RTK "não encontrado", Git 2.43.0 e Python 3.13.18; tema escuro e pt-BR pelo idioma do sistema |

Testes Rust por área:

- `core/tests/process.rs` (6): 15 argumentos hostis (aspas, `& | % ^ < > !`, `$()`, acentos, CJK, vazio) chegam intactos; pasta com espaço, acento, parênteses e `&`; código de saída e as duas saídas; programa que passa do tempo é encerrado; saída limitada a 1 MiB; programa inexistente.
- `core/tests/tools.rs` (5): ferramenta ausente, versão pela primeira linha, falha com a mensagem da ferramenta, `python3` → `python`, formato enviado à interface.
- `core/tests/fsx.rs` (5): cria pastas, substitui sem deixar temporários, recusa caminho sem pasta, mantém a permissão `600`, recusa escrever através de link simbólico.
- `core/src/tools.rs` (1): leitura da primeira linha.

Não verificado nesta fase: macOS e Windows (sem esses sistemas aqui; o CI cobre quando a branch for enviada ao GitHub) e o app no Mac do dono do projeto.
