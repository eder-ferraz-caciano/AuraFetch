# QA Fluxos — rodada 8 (2026-12-30)

Testei pelo MCP de QA (ui_*, qa_fluxos, qa_captura). As evidências estão em `docs/qa/evidencias-fluxos-r8/`.
Estado deixado: o projeto real ficou igual ao encontrado (o hash de áreas+nós bate antes e depois, 82 nós). O exemplo foi recriado. O MCP do app ficou desligado (chkMcp=false), o campo QA vazio e o tema escuro (não foi trocado).

Contagem: CRÍTICO 0 · ALTO 0 · MÉDIO 1 · BAIXO 5 (3 persistentes, 2 novos).

## Reteste

| Bug (r7) | Situação |
|---|---|
| MÉDIO: "Enviar escolhidas" manda tabelas não escolhidas | **Corrigido.** Depois de enviar animal e pesagem para Cadastros a seleção fica vazia. Um segundo envio responde "Escolha uma ou mais tabelas…" e não move nada |
| MÉDIO: mãe não encolhe quando a filha sai ou diminui | **Corrigido quanto ao tamanho.** Filha fora: a mãe vai de 1194 para 1052. Filha encolhida de 900x700 para 200x100: a mãe vai de 1430 para 1052. Mas o **topo** da mãe não volta (ver MÉDIO abaixo) |
| BAIXO: status desatualizado ao escolher "Só: X" | **Ainda ocorre.** Depois de recolher, "Só: Cadastros" mantém "Área Sub QA8 ção recolhida." (07-so-cadastros-status.png) |
| BAIXO: "11 tabela(s) na visão de 10" na sobreposta | **Ainda ocorre** (08-sobreposta.png) |
| BAIXO: lado a lado não reenquadra | Parcial: com uma proposta só, os dois painéis aparecem inteiros, a 15% (09-lado.png). Não retestei a troca de proposta no tema claro |
| BAIXO: emoji some na proposta | **Ainda ocorre.** "Teste r8 🐄 ção" aparece como "Teste r8   ção" na lista e no título (09-lado.png) |
| BAIXO: card longe no Enquadrar | **Ainda ocorre.** Com uma área longe, o Enquadrar fica em 16% e sobra muito espaço vazio (05-mae-deslocada.png) |
| BAIXO: nome das linhas em "Todos os fluxos" | **Ainda ocorre** (06-todos-fluxos.png) |

## Bugs

### [MÉDIO] Quando a filha cresce, ela e a mãe sobem; depois de encolher, a mãe não desce e deixa tabelas fora
- Onde: áreas aninhadas (exemplo).
- Passos: 1. Nova área "Sub QA8 ção", Dentro de Cadastros. Cadastros sobe sozinha de y -464 para -608. 2. `mover_area` da filha para (1400,100), dentro da mãe. 3. `tamanho_area` 900x700. 4. `tamanho_area` 200x100.
- Esperado: a filha cresce para baixo e para a direita a partir de (1400,100). Ao encolher, a mãe volta a envolver as próprias tabelas.
- Obtido: no passo 3 a filha sobe de y 100 para -140 e a mãe de -608 para -848 (altura 1430). No passo 4 a altura volta a 1052, mas o y fica em -848. A mãe passa a cobrir -848..204, e `pesagem` (y 270..422) e parte de `animal` ficam fora da caixa da própria área. A correção da r6 ("área que cresce não sobe") vale para a filha solta, mas não aqui.
- Evidência: 03-sub-grande.png, 05-mae-deslocada.png.

### [BAIXO] Apagar área: a mensagem diz "A área não existe mais." e o estado demora a refletir
- Passos: área Sub QA8 ção selecionada (o formulário mostra o nome), QA = "sim", Apagar.
- Obtido: status "A área não existe mais.", mas `estado` ainda listava r:8. Logo depois, Recolher respondeu "Área Sub QA8 ção recolhida." Novas tentativas repetem a mesma mensagem, e só depois a área some da lista. O campo QA continua com "sim" (não foi consumido). Não consegui isolar se a exclusão ocorreu no primeiro clique.
- Esperado: "Área X apagada." e o formulário limpo, como na r7.

### [BAIXO] Persistentes: status do "Só: X", contagem da sobreposta, emoji, card longe, nome das linhas (ver a tabela).

## Coberto (ok)
- Troca de projeto; Diagrama completo (10 tabelas/29 ligações); Todos os fluxos (6 passos/2 fluxos).
- Busca: "1 card(s) com peso_kg", sem resultado ("Nenhum card com zzz"), limpar.
- Lista por área com Ctrl+clique; Enviar escolhidas; envio sem seleção.
- Áreas aninhadas: criar Dentro de (com acento), mover para fora e de volta ("agora fica dentro de Cadastros"), redimensionar, recolher.
- Proposta pela UI com nova_tabela; lado a lado; sobreposta; aceitar com "sim"; aceitar de novo ("não está pendente (aceita)").
- Import JSON com arquivo inexistente (mensagem clara); Recriar exemplo.
- Aba MCP: desligado; a auditoria lista as ações de UI e de MCP.

## Não testado (nesta rodada)
- Hover em FK, clique em ação/passo e passo a passo (Próximo/Anterior/Tocar).
- Import do JSON válido e dos inválidos; ligar o MCP e usar o stdio.
- Janela estreita e tema claro (o tema não foi trocado, continua escuro).
- Recusar proposta; diff de novo_campo/mover_tabela.
- Zoom por roda e teclado.

## Sugestões de UX
1. Ao redimensionar uma área (filha ou não), manter o canto de cima fixo e recalcular a mãe a partir do conteúdo (min/max), não só da altura.
2. Mensagem de sucesso explícita ao apagar uma área.
3. Usar uma fonte com fallback de emoji na lista e no título das propostas.
