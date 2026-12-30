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
- **Contorno no app** (`forms/diagram/historico.rs`, `enquadrar_longe_dos_botoes`):
  depois de pintar, e no primeiro `on_resize` depois disso, o app chama o `fit` e manda um
  gesto que afasta a vista ancorado na borda direita. Assim a borda esquerda dos nós começa
  em x = 54, depois dos botões. Com a vista de pasta de `src/modulos/diagram`, sem o contorno
  o nó da esquerda fica em x = 40, embaixo dos botões. O teste `tests/diagram.rs`
  (`esquerda_livre`) cobre isso.
- **O que o app não alcança:** o clique no ⛶ chama o `fit` por dentro do NodeGraph, sem
  evento. Depois dele a coluna da esquerda volta para x = 40. O app só corrige quando o grafo
  é repintado ou muda de tamanho pela primeira vez. Isso só se resolve no Aylis.
