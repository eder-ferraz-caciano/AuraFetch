# Testes de API: relatório final

Branch `feat/testes-api` (worktree `AuraFetch-testes-api`). Último commit: `94ca8ff`. Data: 2026-12-25.

**Situação:** aprovado na r8, a rodada de confirmação às cegas. Não sobrou nenhum achado CRÍTICO, ALTO ou MÉDIO; ficaram 4 BAIXOS, listados abaixo. Os commits são todos locais, sem push.

## O que a tela entrega

- Suítes de testes de API em YAML ou JSON, com:
  - asserções de status, corpo, JSONPath, schema, snapshot e tempo;
  - variáveis, ambientes e segredos do chaveiro;
  - multipart;
  - `antes` e `depois`.
- A tela Testes de API (Ctrl+0):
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
| r8 | (nenhum) | confirmação: os 10 itens da r7 corrigidos, regressão ok |

Os relatórios de cada rodada estão em `docs/qa/QA-testes-api-2026-12-25*.md` e não entram em commit.

**Verificação do último commit:**
- `aylis-tool check`: 0 erros e 0 avisos.
- `cargo build`: sem avisos.
- `cargo test`: 298/298.
- `cargo test --features qa`: 299/299, em 10 execuções seguidas sem falha.

## Pendências BAIXAS da r8 (não bloqueiam)

1. Depois de recuperar um rascunho e salvar, a nova edição volta a mostrar "↺ Rascunho recuperado". O aviso só some quando se troca de suíte.
2. Com a barra "mudou no disco" aberta (conflito com o app aberto), o Salvar continua habilitado. Ele não grava nada, mas também não avisa.
3. O rótulo do editor e o botão `Rodar "…"` cortam o texto antes do necessário.
4. Na barra de pergunta, o Tab percorre os botões da direita para a esquerda.

## Depende do Eder

- **Push** da branch `feat/testes-api`. Os 13 commits são todos locais.
- **Merge com `feat/desktop-aylis`.** Essa branch avançou depois que a `feat/testes-api` foi criada, então o merge (ou rebase) precisa ser feito e revisado por ele. Arquivos com mais chance de conflito:
  - `desktop/forms/principal.json`;
  - `desktop/rust/src/forms/principal.rs`;
  - `desktop/rust/generated/`: depois do merge, rodar `aylis-tool generate`;
  - os temas `desktop/themes/*.json`;
  - `desktop/rust/Cargo.toml`.
- **Reportar ao Aylis** o bug documentado em `desktop/docs/bugs-aylis.md`: o `transition` apaga o anel de foco depois de `set_enabled` ou `set_text`.
- Opcional: decidir se as 4 pendências BAIXAS entram antes do merge.
