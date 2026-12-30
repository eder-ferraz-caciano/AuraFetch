# QA Fluxos — rodada 7 (2026-12-29) — regressão completa

Feita pelo MCP de QA (ui_*, qa_fluxos, qa_captura) e pelo binário stdio. Evidências em `docs/qa/evidencias-fluxos-r7/`.
Estado deixado: projeto real igual ao encontrado (hash de áreas+nós idêntico antes/depois; o único import nele foi o JSON válido, idempotente), exemplo recriado, MCP desligado, campo QA vazio, tema escuro, janela 1200.

Contagem: CRÍTICO 0 · ALTO 0 · MÉDIO 2 · BAIXO 6 (3 persistentes + 3 novos).

## Reteste

| Bug | Situação |
|---|---|
| r6 BAIXO: redimensionar a filha faz ela e a mãe subirem | **Corrigido** no redimensionar (Sub fica em y 444; 10-sub-grande.png). Resta: ao *criar* a filha a mãe sobe 96 px (y 0 → -96) e, ao crescer, a mãe pula para a direita (x 1071 → 1647) e não volta |
| r6 BAIXO: formulário da área apagada mantém o nome | **Corrigido**: volta a "Nova área" com nome vazio e mãe "(nenhuma)" (14-apos-apagar.png) |
| r5/r6 BAIXO: card isolado longe e Enquadrar | **Ainda ocorre**: zoom 10%, diagrama num canto, card fora (30-card-longe.png) |
| r5/r6 BAIXO: "Todos os fluxos" sem nome das linhas | **Ainda ocorre** (02-visao-1.png) |
| r5 BAIXO: tabela nova fora do painel no lado a lado | **Corrigido**: card verde inteiro (19-lado-a-lado.png) |
| r5 BAIXO: emoji some na proposta | **Ainda ocorre** na lista e no título (21-aba-propostas.png, 26-820-propostas.png) |
| r5 BAIXO: a 820 px o Enquadrar não cabe | **Corrigido**: barra quebra em 3 linhas, tudo visível (25-janela-820.png) |
| r5 MÉDIO: mãe não encolhe ao apagar a filha | Continua corrigido (1262 → 540). Mas ver MÉDIO 2 (mover/encolher a filha) |

## Bugs

### [MÉDIO] Depois de "Enviar escolhidas" a seleção pula para outras tabelas
- Onde: aba Tabelas → lista por área (exemplo)
- Passos: 1. Clicar em `raca`, Ctrl+clique em `animal` (ambas em Movimentação). 2. Destino Cadastros → Enviar escolhidas ("2 tabela(s) foram para a área Cadastros"). 3. Sem clicar em nada, destino Auditoria → Enviar escolhidas.
- Esperado: seleção limpa (ou seguindo raca/animal).
- Obtido: após o passo 2 aparecem selecionadas `vacina` e `pesagem` (as linhas que ficaram nas posições antigas). O passo 3 enviou vacina e pesagem para Auditoria sem o usuário escolhê-las.
- Evidência: 16-selecao-deslocada.png

### [MÉDIO] Tirar a filha de dentro (ou encolhê-la) não encolhe a mãe; a filha fica desenhada sobre a mãe sem ser filha
- Onde: áreas aninhadas (exemplo)
- Passos: 1. Nova área "Sub QA7 ção", Dentro de Cadastros. 2. `tamanho_area` 900x700 (Cadastros vai a 944x1262). 3. `mover_area` para (1200,100).
- Obtido: status "A área Sub QA7 ção saiu de dentro de outra", mas ela fica em (1645,468), em cima de Cadastros, e Cadastros continua com 1262 de altura (11-sub-movida.png). Movida para longe (0,1500), a mãe também não encolhe. Reduzida a 300x200 e posta de volta (fica filha de novo), a mãe segue com 1262. Só encolhe quando a filha é apagada.
- Esperado: a mãe se ajusta ao conteúdo ao sair/encolher a filha; uma área que saiu não deve ficar sobreposta à mãe.

### [BAIXO] Status desatualizado ao filtrar "Só: X"
- Passos: recolher/abrir Movimentação; escolher "Só: Cadastros".
- Obtido: status continua "Área Movimentação aberta." (18-so-cadastros.png). Só volta ao resumo em "Todas as áreas".

### [BAIXO] Contagem estranha na comparação sobreposta
- Passos: proposta com `nova_tabela` → "Sobreposta".
- Obtido: "11 tabela(s) na visão de 10" (20-sobreposta.png).

### [BAIXO] Lado a lado não reenquadra ao escolher outra proposta (tema claro)
- Passos: escolher a proposta #3 (novo campo em lote) com "Lado a lado"; clicar Enquadrar.
- Obtido: zoom fica em 23%, os dois painéis cortados e a tabela alterada (lote) fora da tela; Enquadrar não muda (28-claro-lado-a-lado.png, 29-claro-lado-enquadrar.png).

### [BAIXO] persistentes: card longe no Enquadrar; nome das linhas em "Todos os fluxos"; emoji na proposta (veja a tabela).

## Coberto (ok)
- Visões: completa (41 tabelas/188 ligações), Tabelas (101), Todos os fluxos (47 passos/12 fluxos), Fluxo: Leite (5 tabelas).
- Hover em FK (`lactacoes.animal_id` → ligação em foco), sair.
- Clique em tabela (detalhe "Usada por: Registrar parto (I)"), em ação (abre aba Ações, "3 passo(s)"), em passo (seleciona a ação).
- Passo a passo: Próximo para no último, Anterior volta ao resumo, Tocar, Limpar.
- Busca: "Resultado n de m" no status, sem resultado ("Nenhum card com…"), acento, limpar.
- Enquadrar; arrastar card para dentro/fora de área.
- Áreas aninhadas: criar com "Dentro de" (nome com acento), redimensionar, mover para fora e de volta, apagar com "sim".
- Recolher/abrir área; filtro "Só: Cadastros"; Enviar escolhidas com Ctrl+clique.
- Propostas: mensagens claras para chaves erradas (`nome` em nova_area, `fk`); criar com nova_area + nova_tabela + mover_tabela + novo_campo; lado a lado; sobreposta; aceitar com "sim"; aceitar de novo ("não está pendente (aceita)"); recusar sem/com "sim"; remover_tabela em uso recusada na criação (UI e MCP).
- Import JSON: válido (idempotente, sem mudança); inválidos qa3 (área, campo, ação repetida, fluxo sem nome, formato, lista, projeto novo, operação DROP, tabela da operação, passo, tabela fantasma, truncado, vazio, versão 2, .txt, inexistente, caminho vazio): todos com mensagem clara e nada mudou; caixa diferente casa com o projeto.
- MCP: ligar; stdio com o comando da aba (14 ferramentas, rc 0, stderr vazio; ferramenta inexistente → -32602); proposta #3 chega pendente; auditoria lista ok/erro e ações da UI; desligar → rc 2 com mensagem.
- Janela 820 px e tema claro.

## Não testado
- Zoom por roda/pinça (o MCP de QA não expõe roda); só o zoom do Enquadrar/busca.
- Arrastar card para dentro de Auditoria em (720,60) caiu "sem área" (talvez colisão com o card existente); não concluído.
- Proposta chegando pelo MCP com a aba aberta sem trocar de projeto (atualização ao vivo).
- Teclado (Tab/Enter/Escape) além do Enter na busca.

## Sugestões de UX
1. Limpar a seleção da lista depois de "Enviar escolhidas".
2. Mãe se ajustar sempre ao conteúdo (sair/encolher filha), não só ao apagar.
3. Nome do fluxo à esquerda de cada linha em "Todos os fluxos"; Enquadrar ignorando cards isolados muito longe (ou avisando).
4. Reenquadrar automaticamente a comparação ao trocar de proposta, focando no que muda.
