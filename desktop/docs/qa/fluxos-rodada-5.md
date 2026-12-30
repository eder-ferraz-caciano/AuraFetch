# QA Fluxos — rodada 5 (2026-12-29)

Teste às cegas pelo MCP de QA (ui_*, qa_fluxos, qa_captura) e pelo MCP stdio, app já aberto na tela Fluxos, janela 1200x763. Evidências em `docs/qa/evidencias-fluxos-r5/`. JSONs da rodada em `/tmp/claude-1000/s/683138209353/scratchpad/qa5/`.

Estado final: projeto real com 41 tabelas, 4 áreas, 41 ações, 12 fluxos; reimportado uma vez com o JSON original e o estado do diagrama (nós e áreas, nas visões "Diagrama completo" e "Fluxo: Compra / ATF") ficou idêntico ao de antes. Visão "Diagrama completo", "Todas as áreas", aba Tabelas. Exemplo recriado com "Recriar exemplo". MCP desligado, campo QA vazio, janela de volta a 1200.

Contagem de bugs novos/persistentes: CRÍTICO 0 · ALTO 0 · MÉDIO 1 · BAIXO 6.

## Reteste da rodada 4

| Bug (r4) | Situação |
|---|---|
| MÉDIO: área com "Dentro de" nasce fora da mãe / filha cresce para fora / mover tira da mãe | **Corrigido**: Sub QA5 nasceu dentro de Cadastros (a mãe cresceu para caber); `tamanho_area` 900x700 fez a mãe crescer junto (944x926); mover para dentro da mãe mantém `mae: r:5`; mover para longe tira da mãe (comportamento coerente com arrastar para fora). Obs.: ao redimensionar, a filha subiu 592 px (y 156 → -436) em vez de crescer a partir do canto (03-sub-redimensionada.png) |
| MÉDIO: zoom do passo corta as tabelas | **Corrigido**: passo 3 do Compra / ATF enquadra movimentacoes_estoque e camadas_estoque inteiras (01-passo3.png) |
| BAIXO: rótulo de zoom não acompanha o passo | **Corrigido**: rótulo 61%, estado 0,609 |
| BAIXO: aba "MCP" cortada | **Corrigido**: inteira a 1200 com "Propostas (1)" (05-diff.png) e a 820 (07-janela-820.png) |
| BAIXO: card a ±6000 e Enquadrar | **Ainda ocorre** (04-card-longe.png): zoom 10%, card fora |
| BAIXO: mensagem do import mistura totais | **Corrigido**: "0 área(s) nova(s); tabelas: 0 nova(s), 41 completada(s); ações: 0 nova(s), 41 atualizada(s); fluxos: 0 novo(s), 12 atualizado(s)" |
| BAIXO: recusa de remover_tabela sugere o impossível | **Corrigido**: manda tirar FKs na proposta e "as operações das ações na aba Ações" (UI e MCP) |
| BAIXO: exemplo da proposta vazia com tabela inexistente | **Corrigido**: só "A proposta não tem nenhuma mudança." |
| Pendente r3: mãe não encolhe depois de apagar a filha | **Ainda ocorre** (MÉDIO abaixo) |

## Bugs

### [MÉDIO] A área mãe não encolhe depois de apagar (ou esvaziar) a filha
- Onde: aba Tabelas → áreas (exemplo, visão Tabelas)
- Passos: 1. Nova área "Sub QA5" dentro de Cadastros. 2. `tamanho_area` 900x700. 3. Apagar a Sub (sim).
- Esperado: Cadastros volta a um tamanho que caiba nas tabelas dela (era 531x204).
- Obtido: Cadastros fica com 944x926, um retângulo enorme e vazio que empurra o Enquadrar e ocupa o diagrama. Persistente desde a r3.
- Evidência: 03-sub-redimensionada.png (antes de apagar); estado: `r:5 Cadastros 361,-640 944x926` depois do apagar.

### [BAIXO] Enquadrar ainda não mostra card isolado longe
- Passos: arrastar t:usuario para (-99999,-99999); Enquadrar.
- Obtido: zoom 10% (mínimo), diagrama vira ponto no canto e o card fica fora. Evidência: 04-card-longe.png

### [BAIXO] Enquadrar corta o topo da área mãe depois do crescimento
- Passos: o cenário do MÉDIO acima antes de apagar a Sub; Enquadrar.
- Obtido: o cabeçalho de Cadastros fica cortado na borda de cima do diagrama (03-sub-redimensionada.png).

### [BAIXO] Diff "como vai ficar": tabela nova colocada fora do painel
- Passos: proposta com `nova_tabela vacina_qa5`; "Lado a lado".
- Obtido: o card verde da tabela nova aparece cortado na borda direita do painel "Como vai ficar" (05-diff.png). Também "(1 campos)" no resumo.

### [BAIXO] Emoji some na lista e no título da proposta
- Título "QA5 campo 😀 ç": a lista e o cabeçalho mostram um espaço em branco no lugar do emoji (05-diff.png). O texto está certo no dado (`ui_items` traz o emoji); é a fonte.

### [BAIXO] Visão "Todos os fluxos" sem nome das linhas
- Ao abrir, zoom 20%: 12 linhas de cards sem nenhum rótulo legível de qual fluxo é cada uma (06-todos-fluxos.png). O status diz "0 tabela(s) na visão de 41", o que também confunde.

### [BAIXO] Janela de 820 px: o diagrama real não cabe nem no zoom mínimo
- Passos: janela 820, visão Tabelas do projeto real, Enquadrar.
- Obtido: zoom 10% e o diagrama continua cortado à esquerda e à direita (08-820-enquadrar.png). Dá para usar com pan, mas o Enquadrar não cumpre o nome.

## Regressão geral (ok)
- Visões: completo, Tabelas, Todos os fluxos, Fluxo: X; filtro "Só: Cadastros" (2 tabelas na visão de 10).
- Hover em FK (`pesagem.animal_id` → ligação 10, foco em pesagem e animais); sair limpa; clique abre detalhe ("Usada por: Excluir pesagem errada (D), Registrar pesagem (I)").
- Passo a passo: texto "passo 3 de 7", Limpar.
- Busca por `ui_set`: "3 card(s) com "vacina"", "Nenhum card com ..." para ZZZ, `<script>`, "çã".
- Propostas: criar, lado a lado, aceitar com sim, duplo Aceitar ("não está pendente (aceita)"), recusar sem sim → aviso e nada feito; com sim → recusada.
- Import JSON: reimport idempotente no real; projeto com caixa diferente casa com o exemplo; arquivo inexistente, JSON truncado ("acabou na linha 1, coluna 500") e nome de tabela de 301 caracteres com mensagens claras. Importar o JSON do real no exemplo dá 447 problemas e nada muda (esperado: o JSON não traz campos).
- MCP stdio (ferramentas novas `criar_rascunho`/`editar_rascunho`): rascunho → editar → `propor_mudanca` com `proposta` vira pendente; editar proposta aceita, id inexistente, projeto inexistente, tabela inexistente, fluxo 9999, injeção no nome: todos recusados com mensagem em português; código de saída 0, stderr vazio. Desligado: rc 2 com mensagem clara. Auditoria lista cada chamada (ok/erro) e as ações da UI (recusar_proposta, desligar_mcp).

## Não testado / limitações
- `ui_type` e `ui_key` não chegaram à tela nesta rodada (o texto não entrou em nenhum Edit, nem no edtNomeArea), igual à reta final da r4; por isso Enter/Shift+Enter e Escape na busca ficaram sem conclusão. Provável problema do harness (foco da janela), não confirmado.
- Roda do mouse, pan, arrastar real, diálogos nativos, banco real, Tema claro, Tab, leitor de tela.
- `criar_rascunho` vazio é recusado ("não tem nenhuma mudança"): não sei se é intenção (um rascunho poderia começar vazio).
- Rascunho visível ou não na lista da UI antes de enviar.

## Sugestões de UX
1. Encolher a mãe ao apagar/esvaziar filhas (ou botão "Ajustar ao conteúdo").
2. Rótulo com o nome do fluxo à esquerda de cada linha em "Todos os fluxos".
3. Enquadrar: ignorar cards isolados muito longe ou avisar "1 card fora".
4. Redimensionar área a partir do canto, sem deslocar a posição.
5. No diff, enquadrar o "como vai ficar" incluindo as tabelas novas.
