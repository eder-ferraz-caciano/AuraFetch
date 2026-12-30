# QA Fluxos — rodada 11 (2026-12-30, confirmação)

Testei pelo MCP de QA (ui_*, qa_fluxos, qa_captura) e pelo binário stdio (`--mcp-fluxos --banco …`). Evidências em `docs/qa/evidencias-fluxos-r11/`.
Estado deixado: o projeto real ficou como encontrado (82 nós; o hash de áreas+posições é o mesmo antes e depois). O exemplo foi recriado no fim e voltou ao estado inicial (mesmo hash do começo). MCP desligado (o binário sai com código 2 e mensagem), campo QA vazio, tema escuro, janela de 1200 px, aba Tabelas.

Contagem: CRÍTICO 0 · ALTO 0 · MÉDIO 0 · BAIXO 2.

## Reteste da r10

| Item | Situação |
|---|---|
| ALTO: apagar área ("A área não existe mais.") | **Corrigido.** Área recém-criada "DelX", a "Auditoria" original (escolhida pela lista; a tabela dela foi para "Sem área") e uma filha que virou raiz (mãe → (nenhuma), Salvar, Apagar): todas dizem "Área apagada (as tabelas dela ficaram sem área)." e somem do diagrama e da lista (01-apagar-auditoria.png) |
| MÉDIO: filha que cresce deixa tabelas da vizinha para trás | **Corrigido.** Filha em Cadastros para 900x700: Cadastros cresce para 1262, Movimentação desce 726→1302 e as 4 tabelas descem juntas (animal, aplicacao_vacina, pesagem 778→1354; movimentacao 1012→1588) (02-filha-cresce.png). Encolher para 240x120: a mãe volta a 682; Movimentação fica onde está (regra "área nunca sobe" da r8) (03-filha-encolhe.png) |
| MÉDIO (também visto): aceitar mover_tabela não leva o card | **Corrigido.** Depois do aceite, `vacina` fica em (732,1784), dentro de Movimentação (y 1302–1914); contagens 4/5 (07-aceita-mover.png) |
| BAIXO: mover_area para lugar ocupado/longe sem aviso | **Corrigido.** Sobre `vacina` e para (30000,-20000): status "A área não coube onde foi solta (cobria outra área ou card, ou ficava longe demais do resto) e foi para o lugar livre mais perto." (04-mover-ocupado.png). Ao ir para longe, a filha saiu da mãe (mae = nenhuma) — coerente com soltar fora |
| BAIXO: linha de import na auditoria quebrada | **Corrigido.** Uma linha: `… · ui · importar_json · Manejo Animal (exemplo) ← ex2.json · 1 área(s) nova(s) · tabelas: … · fluxos: …` (o fim é cortado com reticências na lista, mas o projeto e o arquivo aparecem) (08-auditoria.png) |
| BAIXO: descrição "A CONFIRMAR" invisível | **Corrigido.** Ao escolher "Fluxo: Compra / IATF?" a barra de status mostra "Compra / IATF?: (A CONFIRMAR: o nome original era "Compra / ATF"; …)" (09-compra-iatf.png) |
| BAIXO: texto da proposta aceita | **Corrigido.** Antes: "área de vacina: Cadastros → Movimentação"; depois do aceite: "área de vacina → Movimentação" (sem o "Movimentação → Movimentação") |
| BAIXO: Aceitar/Recusar em proposta não pendente | **Corrigido.** Na aceita e na recusada os dois botões ficam desabilitados; clicar Aceitar na recusada responde direto "A proposta #2 não está pendente (recusada): nada a fazer." sem pedir confirmação |

## Bugs

### [BAIXO] Depois de "Limpar" o passo a passo, Próximo e Tocar ficam desabilitados
- Onde: aba Ações → Passo a passo, visão "Fluxo: ATF" (exemplo).
- Passos: 1. Escolher a visão "Fluxo: ATF". 2. Próximo (passo 1). 3. Limpar.
- Esperado: voltar ao começo com Próximo/Tocar disponíveis (a visão continua sendo o fluxo ATF).
- Obtido: Próximo e Tocar ficam desabilitados e o texto pede "Escolha uma ação ou um fluxo"; escolher de novo o mesmo item do seletor de visão não é possível (já está escolhido). É preciso trocar de visão e voltar, ou escolher uma ação na lista. 
- Evidência: 10-limpar-passo.png.

### [BAIXO] Mensagem longa de import recusado ocupa a tela toda
- Onde: barra de status, depois de um import JSON recusado (ex.: 454 problemas).
- Passos: 1. Importar um JSON incompatível (ex.: `qa3/caixa.json` com "aberto"). 2. Olhar a tela, sobretudo a 820 px.
- Obtido: a lista de 20 problemas + "… e mais 434" vai também para a barra de status; a 820 px o diagrama e o painel lateral ficam espremidos no rodapé (só ~140 px visíveis) até a próxima ação trocar o status. A 1200 px ocupa metade da altura. A lista completa já aparece na aba Importar.
- Evidência: 13-claro-820-propostas.png, 14-status-longo-1200.png.

## Coberto (ok)
- Visões: Diagrama completo, Tabelas (13 ligações), Todos os fluxos ("6 passo(s) de 2 fluxo(s)"), Fluxo: ATF, Fluxo: Venda, Fluxo: Compra / IATF? (real); filtro "Só: Movimentação"/"Todas as áreas" com status certo.
- Hover em FK `animal.raca_id`: ligação 0, nós animal/raca; `sair` limpa.
- Clique em tabela (detalhe com "Referenciada por" e "Usada por") e em ação (seleciona e dá zoom).
- Passo a passo: Próximo 1→4, desabilitado no último, Anterior, Limpar (ver BAIXO); Tocar/Parar no fluxo Venda.
- Busca: "brinco" → "1 card(s)"; "zzz😀" → "Nenhum card"; limpar.
- Áreas aninhadas: criar filha, redimensionar (cresce/encolhe), mover (ocupado/longe), tirar da mãe, apagar; recolher/abrir Cadastros.
- Lista por área: clique + Ctrl+clique em 2 tabelas, "Enviar escolhidas" para QA11Imp → "2 tabela(s) foram para a área QA11Imp.", a área cresce e a seleção da lista é limpa (11-enviar-escolhidas.png).
- Propostas por stdio (mover_tabela e nova_tabela): Só o atual, Lado a lado (05-lado.png), Sobreposta ("11 tabela(s) na visão de 11", 06-sobreposta.png), aceitar #1, recusar #2; contador "Propostas (2)" → "(1)".
- Import JSON: outro projeto aberto → pergunta com os dois nomes; vazio/"talvez" repetem a pergunta; "aberto" com o JSON real no exemplo recusa (454 problemas, nada importado); "arquivo" com o real aberto e um JSON do exemplo troca para o exemplo e importa (1 área); o real não mudou. 18 inválidos de qa3/qa4 recusados com mensagem clara; caminho inexistente e pasta também.
- MCP: ligar (mostra o comando com --banco), stdio (initialize, tools/list com 14 ferramentas, propor_mudanca, listar_propostas), `lixo {` → -32700, método desconhecido → -32601, auditoria, desligar (sai com código 2 e mensagem).
- Tema claro e janela de 820 px: barra em 3 linhas, abas legíveis (12-claro-820.png).

## Não testado
- Import pelo banco (sem servidor PostgreSQL/MySQL no ar).
- Diálogos reais (sem modo QA), zoom por roda/teclado e foco por Tab.
- Arrastar card/área com o mouse de verdade (só `arrastar`/`mover_area` do qa_fluxos).

## Sugestões de UX
1. A lista de propostas continua sem se atualizar sozinha quando o MCP cria propostas: só aparecem ao trocar de projeto.
2. Clicar "Apagar" área sem área escolhida não faz nada nem avisa (o status anterior fica); poderia dizer "Escolha uma área".
3. Encolher uma filha deixa um vão grande entre a mãe e a área de baixo (regra de nunca subir); um aviso "use Organizar para fechar os vãos" ajudaria.
4. Uma filha que vira raiz continua desenhada no mesmo lugar, por cima da antiga mãe, até ser movida.
