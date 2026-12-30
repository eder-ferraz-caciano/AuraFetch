# QA Fluxos — rodada 9 (2026-12-30)

Testei pelo MCP de QA (ui_*, qa_fluxos, qa_captura) e pelo binário stdio (`--mcp-fluxos`). As evidências estão em `docs/qa/evidencias-fluxos-r9/`.
Estado deixado: o projeto real ficou igual ao encontrado (o hash de áreas+nós bate antes e depois, 82 nós; o import do JSON válido entrou nele, mas não mudou nada). O exemplo foi recriado. O MCP ficou desligado, o campo QA vazio, o tema escuro e a janela com 1200 px.

Contagem: CRÍTICO 0 · ALTO 0 · MÉDIO 0 · BAIXO 6 (2 persistentes, 4 novos).

## Reteste

| Bug (r8) | Situação |
|---|---|
| MÉDIO: filha que cresce faz ela e a mãe subirem; tabelas ficam fora da mãe | **Corrigido.** Filha criada dentro de Cadastros: o y da mãe fica em 0. Filha em 900x700: a mãe cresce para baixo (altura 1262, y 0). Filha em 200x100: a mãe volta para 662, y 0, e todas as tabelas continuam dentro (01-sub-grande.png, 02-sub-pequena.png). Ver o BAIXO novo sobre o deslocamento lateral |
| BAIXO: apagar área dizia "A área não existe mais." | **Corrigido.** Status "Área apagada (as tabelas dela ficaram sem área).", a área some do estado na hora, o formulário fica limpo e a mãe volta para 540 |
| BAIXO: status desatualizado ao escolher "Só: X" | **Ainda ocorre.** Depois de apagar a área, "Só: Movimentação" mantém "Área apagada…" (03-so-movimentacao.png) |
| BAIXO: "11 tabela(s) na visão de 10" na sobreposta | Não retestado com nova_tabela. Com mover_tabela e novo_campo, o status diz "10 de 10" |
| BAIXO: emoji some na proposta | Não retestado (as propostas desta rodada não tinham emoji). "ção" aparece certo |
| BAIXO: card longe no Enquadrar | Não retestado |
| BAIXO: nome das linhas em "Todos os fluxos" | Não retestado |

## Bugs

### [BAIXO] A prévia de mover_tabela não mostra a tabela na área nova
- Onde: Propostas, Lado a lado e Sobreposta (tema claro).
- Passos: 1. Pelo stdio, `propor_mudanca` com `{"tipo":"mover_tabela","tabela":"vacina","area":"Movimentação"}`. 2. Na aba Propostas, escolher a #2. 3. Comparar: Lado a lado e depois Sobreposta.
- Esperado: em "Como vai ficar", `vacina` dentro de Movimentação (5 tabelas).
- Obtido: `vacina` continua dentro de Cadastros, só com a borda amarela de "alterado". Movimentação continua com 4. Só o texto ("área de vacina: Cadastros → Movimentação") conta o que muda.
- Evidência: 09-claro-proposta-mover.png, 11-claro-sobreposta.png.

### [BAIXO] Criar uma filha empurra a mãe para o lado
- Onde: áreas aninhadas (exemplo).
- Passos: Nova área "Sub QA9 ção", Dentro de Cadastros.
- Obtido: Cadastros e as 5 tabelas dela andam de x 1071 para 1647 (+576 px) e não voltam depois que a filha é apagada. Parece que a mãe se afasta de Movimentação para crescer sem sobrepor, mas a mudança de lugar não foi pedida.
- Esperado: a mãe fica onde estava, ou o app avisa que ela foi movida.

### [BAIXO] mover_area para um lugar livre manda a área para outro canto, sem aviso
- Passos: `mover_area` da filha 200x100 para (1960,200), dentro da mãe e sem tocar nenhuma tabela pelo estado (vacina acaba em y 160).
- Obtido: a área vai para (1669,540), o lugar onde foi criada. Para (1960,400) ela fica em (1957,396), como esperado. O status não diz nada.
- Esperado: a área fica onde foi solta, ou o status explica por que mudou de lugar.

### [BAIXO] O stdio não responde a uma linha que não é JSON
- Passos: mandar `lixo {` numa linha para `--mcp-fluxos`.
- Esperado: um erro JSON-RPC -32700 (Parse error) com id null.
- Obtido: nada volta (as outras linhas são respondidas normalmente). O método desconhecido responde -32601, como esperado.

### [BAIXO] Mensagens diferentes para a mesma situação ao recusar de novo
- Recusar uma proposta já recusada: "A proposta 1 não está pendente.". Aceitar a mesma: "A proposta 1 não está pendente (recusada).". Os botões Aceitar e Recusar continuam habilitados numa proposta recusada.

### [BAIXO] Persistente: status do "Só: X" (ver a tabela).

## Coberto (ok)
- Hover em FK: `animal.raca_id` foca a ligação 0 e as tabelas animal/raca, e o resto fica apagado (04-hover-fk.png). Hover na PK `raca.id` mostra a mesma ligação. Hover em campo comum (`brinco`) não foca nada. `sair` limpa tudo.
- Clique em ação: abre a aba Ações, seleciona "Aplicar vacina", preenche o editor (6 operações), mostra os destaques por campo e as cores (05-clique-acao.png).
- Passo a passo: Anterior fica desabilitado no começo; Próximo 1→2→3 com o zoom no passo; no último, Próximo fica desabilitado e um clique a mais não faz nada; Anterior volta. Tocar percorre os 4 passos de "Registrar venda", volta para "Tocar" no fim, e Parar interrompe. Trocar de visão enquanto toca para a animação. Limpar zera o passo. O fluxo "Venda" (2 passos) também funciona (06-fluxo-passo.png). Clicar num passo do fluxo seleciona a ação dele.
- Import do JSON: o válido importa ("41 completada(s)… 12 atualizado(s)"), e importar de novo não muda nada. 16 inválidos de qa3/ e qa4/ são recusados com mensagem clara e "nada foi importado" (área, campo e tabela inexistentes, ação repetida, fluxo sem nome, DROP, passo apontando para ação inexistente, truncado, versão 2, texto puro, lista no lugar de objeto, projeto novo sem schema). Pasta no lugar de arquivo: "é uma pasta, não um arquivo". Caminho vazio: "Escolha o arquivo .json do projeto." O hash não muda depois de nenhum inválido.
- MCP: ligar mostra o comando stdio com `--banco`; tools/list com 15 ferramentas; erros claros (tabela em uso, tabela inexistente, projeto inexistente, proposta vazia); duas propostas criadas aparecem como "(mcp)" com o contador "Propostas (2)"; a auditoria registra cada chamada ok/erro, além de ligar, desligar e recusar. Desligado: o binário recusa com mensagem e código de saída 2.
- Recusar proposta: pede "sim", recusa, a lista mostra [recusada] e o schema não muda (vacina sem o campo novo).
- Tema claro: legível nas telas de proposta, ações e MCP (09, 11, 13).
- Janela de 820 px: a barra de cima quebra em 3 linhas sem cortar, as abas cabem, o diagrama fica estreito, mas usável (12-claro-820.png, 13-claro-820-mcp.png).

## Não testado
- Emoji na proposta, contagem da sobreposta com nova_tabela, card longe no Enquadrar, nomes em "Todos os fluxos".
- Aceitar proposta de mover_tabela (as duas foram recusadas).
- Zoom por roda e teclado e foco por Tab (o MCP de QA não simula roda).
- qa_captura com componente: o parâmetro foi ignorado e a janela inteira foi capturada.

## Observações e sugestões de UX
1. O import do JSON vai para o projeto com o nome escrito no JSON (sem diferenciar maiúsculas), e não para o selecionado: com o exemplo aberto, `caixa.json` ("manejo animal") trocou a tela para o projeto real e importou nele, sem perguntar. Vale pedir confirmação quando o projeto de destino é diferente do aberto.
2. O import pela UI não entra no log de auditoria (só as ações de MCP e ligar/desligar/aceitar/recusar entram).
3. As linhas da auditoria ficam cortadas com "…" e não há como ver a linha inteira.
4. Na prévia lado a lado, a 13% o campo novo e a borda amarela quase não aparecem: dar zoom na tabela alterada ajudaria.
5. Clicar numa ação centraliza nas tabelas, e o card da própria ação fica fora da tela (05-clique-acao.png).
