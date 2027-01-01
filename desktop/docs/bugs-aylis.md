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

Para reportar ao Aylis. Cada item tem a versão, como reproduzir e o contorno usado aqui.

## 1. `transition` no estilo apaga o estado `focused` depois de `set_enabled` / `set_text` (0.26.0)

**O que acontece:** um `Button` cujo estilo do tema tem `"transition"` deixa de desenhar o estado `focused` (o anel de foco) depois que o app chama `set_enabled` ou `set_text` nele em tempo de execução. O foco do teclado chega ao botão (`ui.focused(raiz)` devolve o id dele), mas a pintura sai igual à de sem foco. Os botões que nunca passaram por essas chamadas mostram o anel normalmente.

**Impacto:** acessibilidade. Navegando por Tab, o usuário não vê onde está o foco. No AuraFetch, 4 botões da tela Testes de API (habilitados depois de abrir a pasta) e o botão de tema (texto trocado ao alternar) ficavam sem anel.

**Ambiente:** aylis 0.26.0, renderizador Skia CPU (Linux, Fedora), também no modo headless (`Application::headless()` + `render_rgba`).

**Reprodução mínima:**

1. Tema com:
   ```json
   "Button": {
     "fill": "primary", "text": "on_primary", "transition": "fast",
     "focused": { "border": ["text", 2] }
   }
   ```
2. Um form com dois botões: `btnA` (sempre habilitado) e `btnB` com `"enabled": false` no layout.
3. Em tempo de execução: `btnB.set_enabled(ui, true)`.
4. `ui.set_focus(btnA)`, avançar o relógio (`advance(0.5)`), `render_rgba` → o anel aparece em volta do `btnA`.
5. `ui.set_focus(btnB)`, `advance(0.5)`, `render_rgba` → **nenhum pixel muda** em volta do `btnB` em relação à imagem com o foco em outro lugar.
6. Tirar o `"transition"` do estilo e repetir: o anel aparece no `btnB`.

O mesmo acontece com um botão que recebe `set_text` (no AuraFetch, o `btnTema`, de estilo `ghost`, com `focused` próprio).

**Como medir:** renderizar a janela com o foco no controle e com o foco em outro, e contar os pixels diferentes num retângulo 4 px maior que o controle. Com o bug, dá 0. O teste `desktop/rust/tests/acessibilidade_foco.rs` faz isso para toda a ordem do Tab.

**Contorno no AuraFetch:** os estilos `Button*` dos temas (`themes/aurafetch-dark.json` e `aurafetch-light.json`) estão sem `transition` (as mudanças de hover ficam instantâneas). Quando o Aylis corrigir, a `transition` pode voltar, e o teste de acessibilidade confirma.

**Hipótese:** a animação guarda o estilo "de partida" do controle quando o estado muda (habilitado/texto), e a troca de `focused` depois disso não reinicia nem interpola a partir do estado novo.
