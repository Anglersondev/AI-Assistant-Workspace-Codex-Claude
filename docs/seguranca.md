# Segurança

Requisitos da v2 e como cada um é garantido. Os itens marcados "teste" têm teste automatizado a partir da fase indicada em `matriz-funcionalidades.md`.

| Requisito | Como é garantido |
|---|---|
| Local-first, sem envio de arquivos | O app não tem cliente HTTP para dados de projeto. As únicas conexões de rede são: `git clone`/`git pull` do TokenEconomizer, download do instalador do RTK e consulta de versões, sempre por ação do usuário ou com opção desligável. |
| Sem telemetria | Nenhum código de telemetria. O app nunca chama `rtk telemetry enable`. |
| Sem API key própria, sem guardar tokens | Login é feito pelas próprias CLIs. O app lê só o resultado de `codex login status` e `claude auth status --json`. Arquivos de credenciais nunca são lidos, copiados, migrados nem incluídos em backup (lista de bloqueio, teste). |
| Backup antes de alterar configuração | Fluxo `changeplan` (D-07): o conteúdo é guardado na prévia, comparado de novo antes de aplicar e copiado para `backups/` com manifesto antes de qualquer escrita. A pasta de backups é privada do usuário (0700, arquivos 0600 no Unix), porque são cópias dos arquivos de configuração dele e podem conter o que ele mesmo colocou lá; o app não lê nem mostra esse conteúdo. |
| Escritas atômicas | Arquivo temporário no mesmo diretório, `fsync`, `rename` (D-08). Recusa escrever através de link simbólico que saia do diretório esperado (teste). |
| Sem concatenação de comandos | Só `program` + lista de argumentos (D-06). Nenhuma chamada a `sh -c` ou `cmd /c` com texto montado (teste de revisão por busca no CI). |
| Permissões do Tauri restritas | A interface não recebe o plugin `shell` nem acesso direto ao sistema de arquivos. Ela só chama comandos próprios e tipados. `capabilities/` libera apenas a janela principal, o diálogo de escolher pasta e os eventos do app. CSP sem conteúdo remoto. `freezePrototype` desligado por quebrar o xterm.js (D-16). |
| Operações destrutivas visíveis antes | Remover worktree, restaurar backup, desinstalar integração, apagar `~/.tokeneconomizer`, aplicar perfil: o diálogo mostra o comando exato e os arquivos afetados, e exige confirmação. |
| Falha de plugin não bloqueia agente | Abrir uma sessão não depende de RTK nem do TokenEconomizer (teste com `rtk` e `te` quebrados). |
| Modos perigosos dos agentes | `danger-full-access`, `--dangerously-*` e `bypassPermissions` não aparecem na interface. |
| Dados dos agentes isolados | Os dois agentes compartilham só os arquivos do projeto (`AGENTS.md`, `CLAUDE.md`, instruções, andamento). Nada de `~/.codex` vai para `~/.claude` nem o contrário. |
| Testes nunca tocam a configuração real | Todos os testes usam `HOME`, `CODEX_HOME`, `CLAUDE_CONFIG_DIR` e diretório de dados temporários e CLIs simuladas no `PATH`. |

Riscos que continuam:

- Assinatura: sem Developer ID e notarização no macOS e sem certificado no Windows, o sistema mostra aviso na primeira abertura. A integridade do pacote é conferida por SHA-256; a autenticidade depende das assinaturas.
- O TokenEconomizer e o RTK rodam código de terceiros dentro dos agentes. O app instala só das fontes oficiais e mostra o commit ou a versão, mas não audita o código deles.
- Comandos de verificação configurados pelo usuário rodam com as permissões do usuário. São exibidos antes de rodar.
