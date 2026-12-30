# QA Fluxos — rodada 3 (2026-12-29)

Teste às cegas pelo MCP de QA (ui_*, qa_fluxos, qa_captura), app já aberto na tela Fluxos, janela 1200x763.
Dado: projeto real "Manejo Animal" (41 tabelas, 4 áreas, 41 ações, 12 fluxos) e "Manejo Animal (exemplo)" para os testes destrutivos.
Evidências: `docs/qa/evidencias-fluxos-r3/`. JSONs inválidos usados: `/tmp/claude-1000/s/683138209353/scratchpad/qa3/`.

O app não travou em nenhum momento. Nenhuma ação passou de ~0,3 s (arrastar card/área com 101 ligações: 0,25-0,27 s; Enquadrar, troca de visão, hover, passo: < 0,2 s).

Estado final: projeto real reimportado com o JSON original (41/41/12) e com o nome "Manejo Animal"; exemplo com nome original, alterado pelos testes (raca removida, área "Sanidade QA", lote sem área). MCP desligado como estava.

Contagem: CRÍTICO 0 · ALTO 1 · MÉDIO 7 · BAIXO 10.

## Bugs

### [ALTO] Proposta "remover_tabela" apaga tabela referenciada e some com FK e operações em silêncio
- Onde: Propostas → Aceitar (projeto exemplo)
- Passos: 1. Criar proposta `[{"tipo":"remover_tabela","tabela":"raca"}]` (raca é referenciada por `animais.raca_id` e usada por SELECT na ação "Cadastrar novo animal"). 2. Aceitar com "sim".
- Esperado: recusar como o editor recusa ("Esses campos ainda são usados…"), ou pelo menos avisar na proposta/diff o que vai sumir.
- Obtido: "Proposta #2 aceita". `animais.raca_id` vira `integer` sem FK, a ação "Cadastrar novo animal" passa de 4 para 3 tabelas (o `SELECT raca.*` sumiu). O diff só dizia "remove a tabela raca". Para comparação, `remover_campo lote.id` é recusado corretamente, e Salvar tabela sem o PK também. É o bug ALTO 1 da r1 voltando por outro caminho (e é o caminho que a IA usa pelo MCP).
- Evidência: evidencias-fluxos-r3/05-remover-tabela-proposta.png

### [MÉDIO] Importar JSON de projeto inexistente cria um projeto vazio "fantasma" apesar de "nada foi importado"
- Onde: Importar → Projeto descrito em JSON
- Passos: 1. Com "Manejo Animal" escolhido, importar um JSON igual ao válido mas com `projeto.nome` = "Projeto Novo QA". 2. Clicar Novo projeto com o nome "Projeto Novo QA".
- Esperado: nada muda; mensagem curta explicando que o projeto não existe e que é preciso importar o schema do banco antes (ou criar o projeto).
- Obtido: mensagem "O JSON tem 454 problema(s); nada foi importado" seguida de 20 linhas "tabela X não existe no projeto e veio sem campos". O combo de projetos não muda, mas Novo projeto com esse nome responde "Já existe um item com esse nome."; trocando de projeto, "Projeto Novo QA" aparece, vazio. Ou seja: o projeto foi criado e a mensagem não explica a causa real (projeto novo sem schema).
- Evidência: evidencias-fluxos-r3/03-projeto-fantasma.png

### [MÉDIO] Renomear projeto aceita nome que só muda maiúsculas/minúsculas
- Onde: Renomear projeto
- Passos: com "Manejo Animal" existindo, escolher o exemplo e renomear para "manejo animal".
- Esperado: recusar como já se faz com tabelas e ações ("nomes não diferem só por maiúsculas").
- Obtido: "Projeto renomeado." Ficam "Manejo Animal" e "manejo animal" lado a lado; como o combo reordena por nome, na hora de desfazer acabei renomeando o projeto REAL para "Manejo Animal (exemplo)" (corrigido depois). Com JSON, o import com `"nome":"manejo animal"` vai para o real (busca sem caixa), o que deixa ainda mais ambíguo qual projeto recebe.

### [MÉDIO] Área mãe cresce para caber a filha e não encolhe mais; passa por cima das outras áreas
- Onde: Tabelas → área com "Dentro de" (exemplo)
- Passos: 1. Nova área "Sub ✓ çã", "Dentro de: Cadastros", Salvar: Cadastros vai de 372 para 514 de altura e passa a cobrir o topo de Movimentação (y=462). 2. Pôr a Sub a 8000x8000 (o limite), tirá-la e pôr de novo dentro de Cadastros, depois reduzir a Sub para 180x90. 3. Apagar a Sub.
- Esperado: a mãe se ajusta (encolhe) e as outras áreas são empurradas, como já acontece ao mover uma área sobre outra.
- Obtido: Cadastros fica com 8044x8394 e cobre Movimentação e Sanidade QA inteiras, mesmo depois que a Sub é apagada. Só o "Organizar" conserta (e ele refaz o layout todo).
- Evidência: evidencias-fluxos-r3/07-areas-sobrepostas.png

### [MÉDIO] Janela estreita (820 px): abas Importar e MCP somem e o diagrama não se reenquadra (r1, ainda ocorre)
- Passos: largura da janela = 820.
- Obtido: as abas laterais mostram só "Tabelas, Ações, Propostas", sem seta nem rolagem para Importar/MCP. O diagrama (444 px) continua no zoom de antes, cortado à direita, até clicar Enquadrar, e aí cai para 11%.
- Evidência: evidencias-fluxos-r3/22-janela-820.png

### [MÉDIO] Servidor `--mcp-fluxos` entra em pânico ao fechar a stdin (sai com código 2)
- Passos: ligar o MCP, rodar o comando da aba MCP, mandar initialize / initialized / tools/list / tools/call `listar_projetos` (tudo responde certo) e fechar a stdin.
- Esperado: sair limpo (código 0).
- Obtido: `panicked at rmcp-3.17.1/src/transport.rs:94:11: A Tokio 1.x context was found, but timers are disabled. Call enable_time…`, código 2. Os clientes de IA mostram isso como falha do servidor ao encerrar. (Desligado: recusa com mensagem clara e código 2, ok.)
- Evidência: `/tmp/claude-1000/s/683138209353/scratchpad/mcpout2.txt`
- Obs.: com caminho relativo em `--banco`, o arquivo é procurado na pasta do binário (`bin/dados/fluxos.db`), não na pasta atual.

### [MÉDIO] Escolher a visão "Fluxo: X" não liga o passo a passo
- Passos: 1. Visão "Fluxo: Compra / ATF". 2. Aba Ações → Próximo.
- Esperado: andar pelos passos do fluxo que está na tela.
- Obtido: Próximo/Anterior/Tocar ficam desabilitados e o texto diz "Escolha uma ação ou um fluxo…". Só funciona depois de clicar o fluxo na lista "Fluxos", lá embaixo na aba. Quem abre o fluxo pelo combo (o caminho natural) acha que o passo a passo está quebrado.

### [MÉDIO] Reimportar o JSON recria todos os passos e perde a posição que o usuário deu a eles
- Passos: 1. Visão Fluxo: Compra / ATF; arrastar o passo 1 (p:242) para (2500,100). 2. Importar JSON de novo (o mesmo arquivo).
- Obtido: os passos ganham ids novos a cada import (p:1 → p:48 → p:148 → p:195 → p:242 → p:289) e voltam para a coluna automática; o passo arrastado volta a (2107,258). Tabelas mantêm a posição (ok). Não duplica nada (41 ações, 12 fluxos).

### [BAIXO] Mensagem de proposta com lista vazia de chaves aceitas
- Passos: proposta `[{"tipo":"novo_campo","tabela":"pesagem","xpto":1,"campo":{"nome":"q","tipo":"integer"}}]`.
- Obtido: `chave desconhecida "xpto" (aceitas: ) na linha 1, coluna 89.` (para a chave do campo a lista sai certa).

### [BAIXO] Painel lateral mostra dados do projeto anterior e clicar num passo não abre a ação
- Passos: editar a ação "Cadastrar novo animal" e criar/apagar a área "Sub ✓ çã" no exemplo; trocar para "Manejo Animal".
- Obtido: título "Editar ação Cadastrar novo animal" (ação que não existe no projeto real), campo "Nome da área" com "Sub ✓ çã" (área apagada) sob "Nova área"; o status continua com a última mensagem do outro projeto. Clicar num passo (p:50) no diagrama mostra o passo, mas o editor continua com o título velho; clicar num nó de ação (a:16) abre certo.

### [BAIXO] Busca: não destaca o campo achado e não vai para o próximo resultado
- Passos: buscar "ordem_id" (3 cards); apertar Enter; buscar "produtos".
- Obtido: dá zoom 85% no primeiro card, mas o campo `ordem_id` não é destacado; Enter não vai para o 2º/3º. Em "produtos" seleciona uma ação (a:27) e não a tabela de nome exato `produtos`. A busca não abre a aba Tabelas (o painel continuou no MCP).
- Evidência: evidencias-fluxos-r3/15-busca-ordem_id.png

### [BAIXO] Horários em UTC sem dizer que são UTC
- Proposta "criada em 2026-12-30 02:45:32" e log de auditoria "2026-12-30 02:45…", com o relógio local em 29/12 ~23:45.

### [BAIXO] Texto quebrado ": nenhum passo ainda."
- Passos: visão Fluxo: Compra / ATF sem fluxo escolhido na lista, clicar Anterior.
- Obtido: o rótulo do passo fica ": nenhum passo ainda." (sem o nome antes dos dois pontos).

### [BAIXO] Card/área podem ir para ±20000 e o Enquadrar não consegue mostrar
- Passos: arrastar t:lote para (-99999,-99999) → fica em (-20000,-20000) e sai da área; Enquadrar.
- Obtido: zoom 10% (mínimo) e o resto do diagrama vira um ponto; o card continua fora da tela. Melhorou desde a r1 (antes aceitava qualquer valor), mas o limite ainda é grande demais para o enquadramento.
- Evidência: evidencias-fluxos-r3/08-card-longe.png

### [BAIXO] Textos cortados no painel lateral
- Aba "MCP" sai como "MC" quando a aba Propostas mostra "(1)"; checkbox "MCP do Fluxos ligado (a IA lê e propõe; nada é ap…" cortado; o resumo da proposta não quebra linha ("área de vacina: Cadastros → Sa…"); a ajuda "Verde… Amarelo: alterado" é cortada pela borda inferior.
- Evidência: evidencias-fluxos-r3/04-proposta-lado-a-lado.png

### [BAIXO] Importar do banco mostra o resultado só no status do topo
- O import por JSON escreve o resultado logo abaixo do botão; o import de banco deixa esse rótulo vazio e só muda o status lá em cima (porta inválida, conexão recusada). Erros do sistema em inglês misturados ("No such file or directory (os error 2)", "Permission denied (os error 13)").

### [BAIXO] Abreviação "(S)/(U)/(I)" no detalhe, mas o editor não aceita "S"
- O detalhe da tabela mostra "Usada por: Cadastrar novo animal (S)"; escrevendo `S raca.nome` no editor de operações: "Linha 1: "S" não é INSERT, UPDATE, SELECT nem DELETE." Aceitar a letra ou não usá-la no detalhe.

### [BAIXO] Ainda há trechos de ligações diferentes sobrepostos (r1, bem melhor)
- Contagem por geometria (trechos colineares > 20 px entre ligações para tabelas diferentes): Tabelas 6 (de 101 ligações, o maior com 231 px em x=1956), Diagrama completo 31 (de 188; um de 511 px em y=1634), Fluxo Compra 2, Todos os fluxos 0. Nenhuma linha diagonal e nenhuma atravessa card.

## Reteste das rodadas 1 e 2

| Rodada | Bug | Situação |
|---|---|---|
| r1 ALTO | Remover PK apaga operações e deixa FK órfã | Corrigido no editor (recusa listando os usos). Volta pela proposta remover_tabela (ver ALTO acima) |
| r1 ALTO | Renomear tabela não atualiza FK para si | Corrigido (`mae_id … fk=animais.id`) |
| r1 ALTO | Botões de diálogo não faziam nada | Corrigido (Apagar ação/área/projeto, Aceitar/Recusar, Novo/Renomear, Recriar exemplo pedem "sim" e funcionam) |
| r1 ALTO | Ligar MCP na UI não valia para `--mcp-fluxos` | Corrigido (desligado recusa, ligado responde e audita). Novo: pânico ao fechar |
| r1 MÉDIO | Ligações sobrepostas | Melhorou muito; resta pouco (BAIXO acima) |
| r1 MÉDIO | Linhas tortas/em laço | Corrigido (0 diagonais; o laço restante é a FK para si, legítimo) |
| r1 MÉDIO | Salvar tabela troca visão para "Fluxo: ATF" | Corrigido (continua em Tabelas) |
| r1 MÉDIO | Nome repetido só com caixa | Corrigido para tabela e ação; ainda ocorre em projeto |
| r1 MÉDIO | Proposta ignora chaves desconhecidas / FK | Corrigido (recusa `fk`, `xpto`, FK para tabela inexistente) |
| r1 MÉDIO | nova_tabela sem campos | Corrigido |
| r1 MÉDIO | Porta inválida | Corrigido (abc, 0, 70000 recusados; host "-oProxy" recusado) |
| r1 MÉDIO | Arrastar sobre outro card / qualquer coordenada | Sobreposição corrigida; coordenada limitada a ±20000 (parcial, BAIXO) |
| r1 MÉDIO | Janela 820 px inutilizável | Ainda ocorre (MÉDIO acima) |
| r2 ALTO | Área sobre área aninha e some com ligações | Corrigido (a área é empurrada para fora, ligações intactas) |
| r2 ALTO | Apagar área com QA vazio trava o QA | Corrigido (recusa com aviso no status) |
| r2 MÉDIO | Filha desenhada fora da mãe | Corrigido (a mãe cresce), mas gera sobreposição de áreas (MÉDIO acima) |
| r2 MÉDIO | Redimensionar filha desfaz aninhamento | Corrigido (continua filha) |
| r2 MÉDIO | Valores absurdos de posição/tamanho | Parcial: limitados a ±20000 e 8000x8000 |

## Importar JSON (novidade) — resultado
- Arquivo válido: 41 completadas, 41 ações, 12 fluxos; reimportar não duplica (contagens iguais). Ok.
- Todos os inválidos recusados sem mudar nada, com mensagem clara: campo inexistente, tabela inexistente sem campos, tabela inexistente na operação, passo com ação inexistente, formato 2, operação DROP, área inexistente, ação repetida, fluxo sem nome, `{}`, `[1,2]`, arquivo de texto, JSON truncado, arquivo inexistente, sem permissão.
- Mensagem fraca: `acoes` como objeto → "esperava uma lista [ ... ] na linha 1, coluna 4053" (não diz qual chave).
- Projeto novo só com JSON: recusado, mas cria o projeto vazio e a mensagem não explica (MÉDIO acima).

## O diagrama aguenta o caso real?
- Desempenho: ótimo, tudo < 0,3 s.
- Legibilidade: Enquadrar em "Tabelas" dá 17%, e no "Diagrama completo" 12%: não dá para ler nenhum nome, só retângulos e um emaranhado de 101/188 linhas (evidencias-fluxos-r3/11-real-visao1.png, 10-real-visao0.png). Na prática só fica usável com o filtro por área (Só: Estoque, 43%, legível: 20-filtro-estoque.png), com o hover em FK (apaga o resto e destaca as ligações, muito bom: 16/17-hover-*.png) e com a busca (zoom 85%).
- Passo a passo do Compra / ATF: os 7 passos com operações certas e campos marcados, Tocar e Limpar funcionam; mas o zoom fica em 28% e os campos destacados não são legíveis sem dar zoom (18-passo3.png).

## Não testado
- Zoom pela roda do mouse e pan arrastando o fundo (o QA não manda roda/arraste livre no canvas); arrastar de verdade com o mouse (usei qa_fluxos arrastar).
- Diálogos nativos (Escolher…, confirmações reais): só pelo campo de QA.
- Importar de PostgreSQL/MySQL de verdade (sem banco acessível; só validação e conexão recusada).
- Se reimportar remove ações/fluxos que existem no projeto mas saíram do JSON.
- Recolher área, cor inválida de área, Tema claro, teclado (Tab) e leitor de tela.
- MCP stdio: só listar_projetos foi chamado; propor_mudanca/criar_rascunho pela IA não.

## Sugestões de UX
1. Ao escolher uma visão "Fluxo: X", já preparar o passo a passo desse fluxo e, a cada passo, dar zoom nas tabelas envolvidas (ou um "Enquadrar passo").
2. Com 40+ tabelas, abrir em "Só: <área>" ou num modo "só nomes" (cards recolhidos com o título grande) quando o zoom ficar abaixo de ~35%; esconder as linhas não focadas abaixo de certo zoom.
3. Busca: destacar o campo achado, Enter/Shift+Enter para próximo/anterior, mostrar "1 de 3", preferir tabela de nome exato.
4. Botões de zoom (+ / − / 100%) visíveis; o rótulo "28%" poderia ser clicável.
5. Mensagem de import de JSON: começar pelo motivo ("O projeto X não existe / está sem tabelas: importe antes o schema do banco") em vez de 454 linhas; dizer em "41 ação(ões)" quantas são novas e quantas atualizadas.
6. "Organizar" refaz tudo sem perguntar: pedir confirmação ou oferecer desfazer (não há Ctrl+Z).
7. "Nova área" pega o nome de um diálogo, mas há um campo "Nome da área" logo acima: usar o campo (como "Nova tabela") deixa mais claro.
8. Diff da proposta: listar também o que vai sumir junto (FKs e operações de ações) antes de aceitar.
9. Mostrar a hora local nas propostas e na auditoria.
10. Painel lateral: limpar editor e campos ao trocar de projeto; abas com rolagem/menu quando não couberem.
