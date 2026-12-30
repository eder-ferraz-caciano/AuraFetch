# QA Fluxos — rodada 10 (2026-12-30)

Testei pelo MCP de QA (ui_*, qa_fluxos, qa_captura) e pelo binário stdio (`--mcp-fluxos --banco …`). As evidências estão em `docs/qa/evidencias-fluxos-r10/`.
Estado deixado: o projeto real ficou igual ao encontrado (o hash de áreas+nós bate antes e depois: 82 nós, `a04a3fa7…`). O exemplo foi recriado duas vezes, a última no fim. O MCP ficou desligado, o campo QA vazio, o tema escuro e a janela com 1200 px.

Contagem: CRÍTICO 0 · ALTO 1 · MÉDIO 1 · BAIXO 4.

## Reteste

| Item | Situação |
|---|---|
| Status ao escolher "Só: X" | **Corrigido.** "Mostrando só a área Movimentação." / "Mostrando todas as áreas." |
| Prévia de mover_tabela (lado a lado e sobreposta) | **Corrigido.** Em "como vai ficar", `vacina` aparece dentro de Movimentação, com a borda amarela (06-mover-lado.png, 07-mover-sobreposta.png) |
| Criar filha empurra a mãe para o lado | **Corrigido.** Filha dentro de Cadastros: a mãe fica em x 1071 e cresce para baixo (540→682), e Movimentação desce (630→726) com as tabelas. Ver o MÉDIO novo sobre redimensionar a filha |
| mover_area para lugar ocupado avisa no status | **Ainda ocorre.** Mover a filha para (1093,52), em cima de `propriedade`: ela vai para (1093,1208) e o status diz só "Área Sub QA10 ção gravada."; qa_avisos vazio |
| stdio responde -32700 a linha não-JSON | **Corrigido.** `lixo {` devolve `{"id":null,"error":{"code":-32700,"message":"Parse error: a linha não é JSON"}}`; método desconhecido -32601 |
| Emoji no título da proposta | **Corrigido.** "Mover vacina 🐄 para Movimentação" aparece como "Mover vacina para Movimentação" |
| Enquadrar com card/área longe | **Corrigido.** Card arrastado para (20000,20000) fica em (3215,2816); área movida para (30000,-20000) fica em (4640,-1324), a ~1200 do resto; Enquadrar mostra tudo a 12% (13-enquadrar-longe.png) |
| "Todos os fluxos" com nome do fluxo | **Corrigido.** "ATF — 1 · Cadastrar novo animal", "Venda — 1 · Registrar pesagem" (12-todos-fluxos.png) |
| "N tabela(s) na visão de M" na sobreposta | **Corrigido.** Com nova_tabela: "11 tabela(s) na visão de 11"; com mover_tabela: "10 de 10" |
| Recusar/aceitar proposta já recusada | **Ainda ocorre** (fora da lista pedida): Aceitar numa recusada pede confirmação ("As 1 mudança(s) serão aplicadas") e só depois diz "não está pendente (recusada)". Botões continuam habilitados nela |

## Novidades

| Item | Situação |
|---|---|
| Import JSON com outro projeto aberto pergunta o destino | **Ok.** Mensagem clara com os dois nomes. "talvez" não importa (repete a pergunta, nada foi importado). "aberto" com o exemplo aberto e o JSON do manejo: recusa com 454 problemas, nada importado. "arquivo" com o real aberto e um JSON do exemplo: troca para o exemplo e importa lá (1 área nova); o real não mudou. Mesmo nome com outra caixa (`manejo animal (EXEMPLO)`) não pergunta, como esperado |
| Import pela tela na auditoria | **Ok para o JSON importado com sucesso** (`ui · importar_json · 1 área(s) nova(s)…`). Imports recusados e a tentativa pelo banco (porta recusada) não entram. Ver BAIXO sobre a linha quebrada |
| "Compra / IATF?" com "A CONFIRMAR" | **Parcial.** O nome aparece na lista de fluxos e no seletor de visão; a descrição com "(A CONFIRMAR: …)" existe (listar_fluxos pelo stdio), mas não aparece em lugar nenhum da tela (ver BAIXO). O JSON de teste `manejo-fluxos.json` ainda chama o fluxo de "Compra / ATF" (não importei no real para não criar um fluxo duplicado) |

## Bugs

### [ALTO] Apagar área não funciona: "A área não existe mais."
- Onde: aba Tabelas → editor de área → Apagar (exemplo).
- Passos: 1. Nova área "DelX" (nenhuma mãe) → "Área DelX criada". 2. Apagar → pergunta "Apagar a área "DelX"?… escreva sim". 3. Escrever `sim` no campo QA e clicar Apagar de novo.
- Esperado: "Área apagada…" e a área some.
- Obtido: "A área não existe mais." e a área continua no diagrama, na lista e no banco (listar_areas pelo stdio). Reproduzido com área recém-criada, com uma filha que virou raiz, com a área "Auditoria" original escolhida pela lista e no exemplo recém-recriado. Não há outro jeito de apagar uma área pela tela. Na r9 funcionava.
- Evidência: 05-apagar-area-falha.png, 17-apagar-area-nao-existe.png.
- Observação: não testei sem o modo QA (o diálogo real); pode ser só o caminho da confirmação pelo campo QA, mas é o mesmo caminho que funciona para recusar/aceitar proposta e recriar o exemplo.

### [MÉDIO] Filha que cresce: a área de baixo desce, mas parte das tabelas dela fica para trás (dentro da mãe)
- Onde: áreas aninhadas (exemplo, depois de "Organizar").
- Passos: 1. Nova área "Filha2" dentro de Cadastros. 2. `tamanho_area` da filha para 900x700.
- Esperado: Movimentação desce com as 5 tabelas.
- Obtido: Movimentação desce (y 558→1134) e só `animal` e `vacina` (x 732) descem; `aplicacao_vacina`, `movimentacao` e `pesagem` (x ≥ 1070, na faixa de Cadastros) ficam em y 610/844, por cima da filha e dentro do retângulo de Cadastros. Encolher a filha depois não as devolve, e a mãe não volta a diminuir (fica 1208 de altura). "Organizar" conserta.
- Evidência: 03-filha-pequena-movimentacao.png, 10-filha-cresce-tabelas-ficam.png.
- Também visto: depois de aceitar a proposta mover_tabela (vacina → Movimentação), a contagem passa para 5, mas `vacina` continua desenhada dentro de Cadastros (09-aceita-mover.png). A prévia mostrava a tabela no lugar certo; o aceite não a leva.

### [BAIXO] mover_area para lugar ocupado não avisa (persistente, ver tabela).

### [BAIXO] A linha de importação na auditoria vira 4 linhas e é cortada
- Passos: importar um JSON pela tela; aba MCP → Atualizar.
- Obtido: a entrada aparece como 4 itens da lista ("…1 área(s) no…", "tabelas: …", "ações: …", "fluxos: 0 novo(s), 0 atualiza"), parecendo 4 eventos; o fim é cortado e não diz em qual projeto foi.
- Evidência: 14-auditoria.png.

### [BAIXO] A descrição do fluxo ("A CONFIRMAR") não aparece na tela
- Passos: escolher "Compra / IATF?" na lista de fluxos ou a visão "Fluxo: Compra / IATF?".
- Obtido: só o nome e os passos; a descrição só é visível pelo MCP. O aviso "A CONFIRMAR" não chega a quem usa a tela.
- Evidência: 01-compra-iatf.png.

### [BAIXO] Texto da proposta aceita muda depois do aceite
- Depois de aceitar #1, o detalhe passa de "área de vacina: Cadastros → Movimentação" para "Movimentação → Movimentação" (09-aceita-mover.png). Também persiste o caso de Aceitar/Recusar habilitados numa proposta recusada.

## Coberto (ok)
- Visões: Diagrama completo, Todos os fluxos, Fluxo: X (Compra / IATF?, Venda); filtro "Só: X"/"Todas as áreas".
- Hover em FK `animal.raca_id`: ligação 0, nós animal/raca; `sair` limpa (11-hover-fk.png).
- Clique em tabela (detalhe com referências e "Usada por"), em ação (abre Ações e o editor) e em passo de "Todos os fluxos" (seleciona a ação).
- Passo a passo: Próximo 1→4, Próximo desabilitado no último, Anterior, Limpar; Tocar/Parar no fluxo Venda.
- Busca: "brinco" → 1 card; "zzz😀" → nenhum; limpar.
- Áreas aninhadas: criar filha, redimensionar (cresce/encolhe), mover (livre e ocupado), tirar da mãe, recolher/abrir; apagar falhou (ALTO).
- Lista por área com Ctrl+clique e "Enviar escolhidas" (2 tabelas para Auditoria, que cresce para baixo).
- Propostas por stdio: criar 2, comparar Só o atual / Lado a lado / Sobreposta, recusar (#2), aceitar (#1); contador "Propostas (2)".
- Import JSON: 16 inválidos de qa3/qa4 recusados com mensagem clara (8 de conteúdo testados no real com "aberto", nada importado); caminho inexistente, pasta, vazio. Import pelo banco: porta recusada com mensagem clara.
- MCP: ligar (mostra o comando com --banco), stdio (tools/list com 14 ferramentas, listar_fluxos, listar_areas, propor_mudanca), auditoria, desligar (binário sai com código 2 e mensagem).
- Tema claro e janela de 820 px: barra em 3 linhas, abas e listas legíveis (15-claro-820.png, 16-claro-820-propostas.png).

## Não testado
- Import pelo banco com sucesso (não havia servidor PostgreSQL/MySQL no ar) e, portanto, se ele entra na auditoria.
- Apagar área pelo diálogo real (sem modo QA).
- Zoom por roda/teclado e foco por Tab.

## Sugestões de UX
1. A lista de propostas não se atualizou sozinha quando o MCP criou propostas com a aba aberta: só apareceram depois de trocar de projeto (o rótulo da aba já mostrava "(2)").
2. A pergunta do import fala em "Sim/Não/Cancelar"; botões com os nomes dos projetos seriam mais claros.
3. Imports recusados também poderiam ir para a auditoria (quem tentou, qual arquivo).
4. Na sobreposta, o rótulo "Sobreposta: como vai ficar" cobre os cards de ação do canto superior esquerdo (07-mover-sobreposta.png).
