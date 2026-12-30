# QA Fluxos — rodada 4 (2026-12-29)

Teste às cegas pelo MCP de QA (ui_*, qa_fluxos, qa_captura), app já aberto na tela Fluxos, janela 1200x763.
Dados: "Manejo Animal" (real) e "Manejo Animal (exemplo)" para os testes destrutivos. Evidências em `docs/qa/evidencias-fluxos-r4/`. JSONs da rodada em `/tmp/claude-1000/s/683138209353/scratchpad/qa4/`.

Estado final: projeto real com 41 tabelas, 4 áreas, 41 ações e 12 fluxos (reimportado uma vez com o JSON original, no teste de posição dos passos); o passo 1 do Compra / ATF ficou em (2104,256) em vez de (2107,258) ao ser devolvido, por causa do encaixe na grade. Exemplo: ganhou `pesagem.obs_qa4` (proposta #4 aceita); `usuario` foi movido e devolvido a Cadastros; Cadastros ficou um pouco maior (316 de altura). MCP desligado. Campo QA vazio.

Contagem de bugs novos/persistentes: CRÍTICO 0 · ALTO 0 · MÉDIO 2 · BAIXO 6.

## Bugs

### [MÉDIO] Área criada com "Dentro de" nasce fora da mãe; a filha cresce para fora dela; mover para dentro tira a filha da mãe
- Onde: aba Tabelas → Nova área (exemplo)
- Passos: 1. Pôr "Cadastros" em "Dentro de", nome "Sub QA4" no QA, clicar Nova. 2. Ver o diagrama. 3. `tamanho_area` 900x700 na Sub. 4. `mover_area` da Sub para (1100,40), dentro de Cadastros.
- Esperado: a filha nasce dentro da mãe (a mãe cresce, como na r3) e fica lá ao ser redimensionada ou movida para dentro.
- Obtido: (2) a Sub nasce em (0,1100), longe de Cadastros (1071,-32), mas a lista mostra a Sub sob Cadastros. (3) a filha fica com 900x700 e a mãe continua com 531x316: a filha passa por fora da mãe (é o bug MÉDIO da r2, de volta). (4) a Sub vai para (1104,-92), fora da mãe, e perde a mãe (`mae: null`). Só "Salvar área" com a mãe escolhida pôs a filha dentro.
- Evidência: evidencias-fluxos-r4/09-sub-fora-mae.png, 11-filha-maior-que-mae.png

### [MÉDIO] No passo a passo da visão do fluxo, o zoom centra o card do passo e corta as tabelas do passo
- Onde: visão "Fluxo: Compra / ATF" → Ações → Próximo
- Passos: Próximo 3 vezes (passo 3, "Receber ordem no estoque PEPS", com movimentacoes_estoque e camadas_estoque).
- Esperado: enquadrar o passo e as tabelas dele.
- Obtido: zoom de 85% no card do passo; `movimentacoes_estoque` aparece só pela metade, cortada à esquerda, e `camadas_estoque` fica fora da tela.
- Evidência: evidencias-fluxos-r4/04-passo3.png

### [BAIXO] O rótulo de zoom não acompanha o zoom do passo
- Passos: visão Fluxo: Compra / ATF, Próximo.
- Obtido: o zoom real vai para 0,85 (o estado do diagrama confirma e a tela está claramente em ~85%), mas o rótulo ao lado da busca continua "28%" (04-passo3.png).

### [BAIXO] Aba "MCP" ainda cortada ("MC")
- A 1200 px, quando a aba Propostas mostra "(1)" (08-proposta.png); a 820 px, sempre (05-janela-820.png). As 5 abas existem e as outras 4 aparecem inteiras.

### [BAIXO] Card a ±6000: o Enquadrar não consegue mostrar
- Passos: arrastar t:usuario para (-99999,-99999) → (-6000,-6000); Enquadrar.
- Obtido: zoom 10% (o mínimo); o diagrama vira um ponto no canto e o card continua fora da tela. Melhor que na r3 (o limite era ±20000), mas ainda acontece.
- Evidência: evidencias-fluxos-r4/13-card-longe.png

### [BAIXO] A mensagem do import JSON mistura totais com novidades
- Reimportar o mesmo JSON dá "0 área(s), 0 tabela(s) nova(s), 41 completada(s), 41 ação(ões), 12 fluxo(s)": as áreas contam só as novas, as ações e os fluxos contam todos. Não dá para saber o que mudou.

### [BAIXO] A recusa de remover_tabela sugere algo que a proposta não consegue fazer
- Passos: proposta `remover_tabela auditoria_evento` (usada só pela ação "Registrar venda").
- Obtido: "...remova antes esses usos (outras mudanças da proposta podem fazer isso)", mas nenhum tipo de mudança mexe em ação (os tipos aceitos são nova_tabela, remover_tabela, novo_campo, remover_campo, alterar_campo, nova_area e mover_tabela). Se o uso é de uma ação, a mensagem deveria mandar editar a ação na aba Ações.

### [BAIXO] Exemplo da mensagem "proposta vazia" usa uma tabela que não existe
- A proposta `[]` responde com o exemplo `"tabela": "animal"`; nos dois projetos a tabela se chama `animais`.

## Reteste da rodada 3 (e pendentes)

| Bug (rodada) | Situação |
|---|---|
| ALTO r3: remover_tabela apaga tabela em uso | **Corrigido**: recusa listando FKs e ações (lote, vacina, auditoria_evento), pela UI e pelo MCP stdio (`propor_mudanca`). Tirar a FK na mesma proposta e depois remover a tabela: recusa porque a ação continua usando a tabela; em qualquer ordem, ok |
| MÉDIO r3: JSON de projeto novo cria fantasma | **Corrigido**: mensagem clara ("ainda não existe... Nada foi criado"); Novo projeto com o mesmo nome funciona |
| MÉDIO r3: renomear projeto só mudando a caixa | **Corrigido**: "nomes não diferem só por maiúsculas" |
| MÉDIO r3: mãe cresce e não encolhe, cobre outras áreas | Parcial: não cobriu outras áreas desta vez, mas a mãe ainda não encolhe depois de apagar a filha (204 → 316 de altura); agora a filha nem faz a mãe crescer (MÉDIO acima) |
| MÉDIO r1/r3: janela de 820 px | **Corrigido** em boa parte: 5 abas, a barra quebra em 3 linhas, reenquadra ao estreitar e ao voltar para 1200 (17%). Resta "MC" cortado (BAIXO) |
| MÉDIO r3: pânico do `--mcp-fluxos` ao fechar a stdin | **Corrigido**: código de saída 0, stderr vazio |
| MÉDIO r3: visão "Fluxo: X" não liga o passo a passo | **Corrigido**: Próximo habilitado, "Fluxo "Rebanho": tudo o que faz, em 6 passo(s)"; trocar de fluxo atualiza; voltar para Tabelas desliga. O zoom do passo corta tabelas (MÉDIO acima) |
| MÉDIO r3: reimportar perde a posição dos passos | **Corrigido**: o id do passo é mantido (p:571) e a posição (2504,104) também |
| BAIXO r3: "aceitas: " vazio | **Corrigido** (a chave aparece sem a lista vazia) |
| BAIXO r3: painel com dados do projeto anterior / clicar no passo | **Corrigido**: a troca limpa o editor; clicar no passo abre "Editar ação" e o passo a passo dela |
| BAIXO r3: busca | **Corrigido**: nome exato primeiro (produtos, PRODUTOS), campo destacado, "3 card(s) com "ordem_id" (Enter: próximo)", Enter/Shift+Enter andam pelos 3 resultados, o painel abre a tabela achada, "Nenhum card com ..." quando não acha. Sugestão: mostrar "2 de 3" |
| BAIXO r3: horários em UTC | **Corrigido** (hora local 23:22:59) |
| BAIXO r3: ": nenhum passo ainda." | Não reproduzido (Anterior fica desabilitado no começo; Limpar volta ao texto de ajuda) |
| BAIXO r3: card a ±20000 | Parcial (±6000; BAIXO acima) |
| BAIXO r3: textos cortados | Parcial: "MC" continua |
| BAIXO r3: resultado do import de banco só no topo, erros em inglês | **Corrigido**: "Não importou: O servidor recusou a conexão..." no rótulo; "arquivo ou pasta não existe" em português |
| BAIXO r3: "(S)" no detalhe × editor | Não reproduzido: o detalhe da tabela não mostra mais "Usada por (S)" |
| BAIXO r1/r3: ligações sobrepostas | Não medido nesta rodada |
| Mensagem de proposta com chave desconhecida em `campo` | Ok, lista as chaves aceitas (`nulo`, `padrao`...) |
| Duplo Aceitar | Ok: "A proposta 4 não está pendente (aceita)" |

## Não testado / limitações
- Na reta final, o `ui_type` e o `ui_key` do QA pararam de chegar à tela (o texto não entrava em nenhum campo e o Enter não andava na busca), enquanto `ui_set` e cliques seguiram funcionando. Não consegui dizer se é o app ou o harness (aconteceu depois de um Escape na busca); os testes seguintes usaram `ui_set`. Por isso, Escape para limpar a busca ficou sem conclusão (o texto continuou lá).
- Roda do mouse, pan, arrastar com o mouse de verdade, diálogos nativos, banco real, Tema claro, Tab e leitor de tela.
- Medição das ligações sobrepostas.
- Import JSON com o nome do projeto só mudando a caixa (arquivo preparado em qa4/caixa.json, não rodado).

## Sugestões de UX
1. Passo a passo: enquadrar o card do passo e as tabelas dele juntos e atualizar o rótulo de zoom.
2. Busca: mostrar "2 de 3"; Escape para limpar; na visão Tabelas, avisar que ações só aparecem nas visões de fluxo quando a busca casa com o nome de uma ação.
3. Nova área: usar o campo "Nome da área" (já na tela) em vez do diálogo e criar a área perto do conteúdo, ou dentro da mãe escolhida.
4. Mensagem do import: "N novas, M atualizadas" para cada tipo.
5. Enquadrar: ignorar cards isolados muito longe, ou mostrar um aviso "1 card fora da área visível".
