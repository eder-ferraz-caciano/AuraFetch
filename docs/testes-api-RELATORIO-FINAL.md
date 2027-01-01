# Testes de API: relatório final

Branch `feat/testes-api` (worktree `AuraFetch-testes-api`). Último commit de código: ver `git log` (r9 incluída). Data: 2026-12-25.

**Situação:** aprovado. A r9, de confirmação às cegas, deixou um único resíduo BAIXO, que também já está corrigido. Não há pendência conhecida. Os commits são todos locais, sem push.

## O que a tela entrega

- Suítes de testes de API em YAML ou JSON, com:
  - asserções de status, corpo, JSONPath, schema, snapshot e tempo;
  - variáveis, ambientes e segredos do chaveiro;
  - multipart;
  - `antes` e `depois`.
- A tela Testes de API (Ctrl+T):
  - árvore de suítes, editor, Rodar (tudo, suíte ou caso), Cancelar com a limpeza do `depois`;
  - relatórios HTML e JUnit;
  - histórico.
- "Virar teste", na tela HTTP.
- Importar de OpenAPI, Postman, Insomnia ou curl.
- CLI: `aura_fetch testar …` e `aura_fetch segredo …`, com códigos de saída para CI (0, 1 e 2).
- Proteção do trabalho:
  - Salvar, Descartar ou Cancelar em toda ação que perderia a edição, incluindo fechar a janela;
  - rascunho de recuperação (permissão 600, com a impressão do arquivo de origem);
  - conflito com o disco;
  - suíte apagada ou renomeada por fora;
  - rascunho órfão.
- Máscara de segredos em toda saída (tela, relatórios e CLI), inclusive em formas codificadas.
- Acessibilidade: anel de foco em todos os controles nos dois temas, caixas de seleção com contraste, e a ferramenta `qa_foco` no MCP de QA.

## Histórico das rodadas

| Rodada | Commit | Achados principais corrigidos |
|---|---|---|
| r1 | 417e3b2, 0001e7e | segredos mascarados em toda saída, códigos de saída 2, Virar teste sem token literal, mensagens do YAML em pt-BR |
| r2 | dba23e4 | máscara de segredos codificados (URL, JSON, HTML, base64), Ctrl+C, `segredo --apagar` |
| r3 | 2037f3b | máscara antes de todo corte, Cancelar roda a limpeza, Importar protege segredos, `qa_captura` e `qa_avisos` |
| r4 | f612a52 | uma suíte aberta por caminho com Salvar/Descartar/Cancelar, multipart, abrir pasta inválida, barra lateral que rola |
| r5 | ca54d35 | fechar a janela pergunta, rascunho, conflito com o disco, URL codificada por lugar, anel de foco e `qa_foco` |
| r6 | a594173 | rascunho com a impressão da origem, suíte apagada ou renomeada por fora, parser 100% em português, dois testes intermitentes corrigidos na causa |
| r7 | 94ca8ff | rascunho órfão, ✓ com contraste 3:1, barra de conflito, CLI com ajuda, exportar pergunta antes de sobrescrever |
| r8 | 05476dc | confirmação da r7 (ok); os 4 BAIXOS corrigidos: aviso do rascunho ao salvar, Salvar na barra de conflito, rótulos na largura disponível, Tab da barra |
| r9 | (último commit) | confirmação: 3 de 4 ok; resíduo (botão Rodar com largura fixa) corrigido: o botão cresce com o nome até 320 px |

Os relatórios de cada rodada estão em `docs/qa/QA-testes-api-2026-12-25*.md` e não entram em commit.

**Verificação do último commit:**
- `aylis-tool check`: 0 erros e 0 avisos.
- `cargo build`: sem avisos.
- `cargo test`: 302/302.
- `cargo test --features qa`: 303/303, em 10 execuções seguidas sem falha.

## Pendências

Nenhuma conhecida. Os 4 BAIXOS da r8 e o resíduo da r9 estão corrigidos, cada um com teste.

## Depende do Eder

- **Push** da branch `feat/testes-api`. Todos os commits são locais.
- **Merge com `feat/desktop-aylis`.** Essa branch avançou depois que a `feat/testes-api` foi criada, então o merge (ou rebase) precisa ser feito e revisado por ele. Arquivos com mais chance de conflito:
  - `desktop/forms/principal.json`;
  - `desktop/rust/src/forms/principal.rs`;
  - `desktop/rust/generated/`: depois do merge, rodar `aylis-tool generate`;
  - os temas `desktop/themes/*.json`;
  - `desktop/rust/Cargo.toml`.
- **Reportar ao Aylis** o bug documentado em `desktop/docs/bugs-aylis.md`: o `transition` apaga o anel de foco depois de `set_enabled` ou `set_text`.
