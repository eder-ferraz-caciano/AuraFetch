# Bugs do Aylis vistos pelo AuraFetch

## NodeGraph (aylis-controls-charts 0.26): o Enquadrar deixa nós sob os botões de zoom

- **Onde:** aba Diagram, botão ⛶ (e o enquadramento automático ao ganhar tamanho).
- **Causa no código do Aylis** (`graph.rs`, `NodeGraph::fit`): a margem é fixa em 40 px dos
  quatro lados, mas os botões +/−/⛶ ficam em `x = 12`, com 30 px de largura
  (`BUTTON`), no canto de baixo à esquerda. A coluna de nós da esquerda (encostada na
  margem) fica embaixo dos botões, e o nó do canto de baixo à esquerda é coberto.
- **Também relatado na QA r10** (`out/d_fit.png`): depois do ⛶, a última coluna fica
  cortada à direita e a vista não muda. A conta do `fit` usa `base.bounds()` do controle.
  Se o controle é maior que a área visível do painel, o enquadramento sai maior que a
  tela. Não deu para confirmar sem rodar o app (o MCP do Aylis estava fora do ar).
- **Pedido ao Aylis:** uma margem configurável no `fit` (ou a reserva automática do canto dos
  botões), e a vista exposta (`pan`/`set_view`) para o app poder corrigir.
- **No app:** o NodeGraph não expõe o pan nem a margem, e o ⛶ chama o `fit` por dentro.
  Por isso o AuraFetch ainda não contorna. O `trazer_para_a_vista` usa um gesto para mover a
  vista; o mesmo truque poderia afastar a vista depois do `fit` automático, mas não depois
  do clique no ⛶.
