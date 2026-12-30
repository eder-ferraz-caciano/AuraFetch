# QA Fluxos — rodada 6 (2026-12-29)

Rodada curta, feita pelo MCP de QA (ui_*, qa_fluxos, qa_captura). Evidências em `docs/qa/evidencias-fluxos-r6/`. O projeto real não foi alterado: só foi aberto. O exemplo foi recriado no fim. O MCP ficou desligado e o campo QA vazio.

Contagem: CRÍTICO 0 · ALTO 0 · MÉDIO 0 · BAIXO 4 (persistentes) + 1 BAIXO novo.

## Reteste da rodada 5

| Bug (r5) | Situação |
|---|---|
| MÉDIO: a mãe não encolhe depois de apagar a filha | **Corrigido**: Cadastros 944x1262 com a Sub de 900x700; depois de apagar a Sub (sim), voltou a 897x540 (02-apos-apagar-sub.png) |
| BAIXO: Enquadrar com card isolado longe | **Ainda ocorre** (03-card-longe.png): zoom 10%, diagrama num canto, card fora |
| BAIXO: Enquadrar corta o topo da mãe que cresceu | **Corrigido**: o cabeçalho de Cadastros aparece inteiro (01-sub-grande.png) |
| BAIXO: tabela nova fora do painel no diff | Não retestado |
| BAIXO: emoji some na proposta | Não retestado |
| BAIXO: "Todos os fluxos" sem nome das linhas | **Parcial**: o status agora diz "6 passo(s) de 2 fluxo(s), um fluxo por linha", mas as linhas continuam sem o nome do fluxo (04-todos-fluxos.png) |
| BAIXO: a 820 px o Enquadrar não cabe | Não retestado |

## Bugs

### [BAIXO] Redimensionar a filha faz ela (e a mãe) crescerem para cima
- Onde: aba Tabelas → áreas (exemplo)
- Passos: 1. Nova área "Sub QA6" dentro de Cadastros (nasceu em 383,444). 2. `tamanho_area` 900x700.
- Obtido: a Sub foi para y -132 e Cadastros, com as tabelas dela, subiu de y 0 para -672. Depois de apagar a Sub, Cadastros encolhe mas fica em -672, longe das outras áreas. Mesmo comportamento da observação da r5.
- Esperado: crescer a partir do canto de cima, sem deslocar a mãe.

### [BAIXO] O formulário da área apagada fica com o nome antigo
- Passos: apagar a Sub QA6.
- Obtido: o painel mostra "Nova área" com o nome "Sub QA6" ainda preenchido (02-apos-apagar-sub.png). Se o usuário clicar em Nova, recria uma área com esse nome sem querer.

### [BAIXO] persistentes: card longe no Enquadrar; nome das linhas em "Todos os fluxos" (veja a tabela).

## Regressão rápida (ok)
- Criar uma área filha pelo combo "Dentro de": ela nasce dentro da mãe e a mãe cresce.
- Visões Tabelas, Todos os fluxos e Diagrama completo; Enquadrar.
- Recriar exemplo; trocar de projeto.

## Não testado
Hover/clique/passo a passo, busca (o `ui_set` na busca não gerou aviso, então não deu para concluir), recolher, filtro por área, propostas e diff, import JSON, MCP stdio e auditoria, janela estreita: não houve tempo nesta rodada.

## Sugestões de UX
1. Redimensionar área a partir do canto de cima, sem deslocar a mãe.
2. Limpar o formulário de área depois de apagar.
3. Nome do fluxo à esquerda de cada linha em "Todos os fluxos".
