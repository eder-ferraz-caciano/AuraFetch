# QA Fluxos — rodada 2 (2026-12-29), PARCIAL

Teste às cegas pelo MCP de QA, sem ler o código. Evidências em `docs/qa/evidencias-fluxos-r2/`.

**A rodada ficou incompleta.** Cliquei "Apagar" (área) com o campo QA vazio. Isso abriu o diálogo de confirmação de verdade, numa janela que o QA não alcança. Desde então todas as chamadas `ui_*` e `qa_*` respondem "o app não respondeu a tempo" (o processo `aura_fetch_fluxos` está vivo, sem consumir CPU). Alguém precisa fechar esse diálogo à mão. Ele pede para apagar a área "Sub ✓ çã", que tem a tabela `raca`: responda **Não**. Só o trecho de áreas foi testado.

Resumo (do que deu para testar): CRÍTICO 0 · ALTO 2 · MÉDIO 3 · BAIXO 4

## ALTO

### [ALTO] Pôr uma área sobre outra aninha sem pedir, sobrepõe cards e faz 11 de 13 ligações sumirem
- Onde: visão Tabelas, arrastar área
- Passos: 1. `mover_area r:1` (Cadastros) para (900,50). Ela fica só parcialmente sobre Movimentação, cuja borda esquerda está em x=1088.
- Esperado: recusar ou empurrar, ou só aninhar quando a área cair inteira dentro da outra, sem cards sobrepostos.
- Obtido: aparece "A área Cadastros agora fica dentro de Movimentação". A mãe passa a contar 9 tabelas, mesmo com a filha saindo pela esquerda dela. Os cards ficam uns sobre os outros (`lote` sobre `animal`). 11 das 13 ligações ficam com `pontos` vazios e somem da tela. Nada avisa. "Organizar" recupera, mas mantém o aninhamento.
- Evidência: `03-area-sobreposta.png`

### [ALTO] "Apagar área" com o campo QA vazio trava todo o acesso de QA
- Onde: aba Tabelas, Apagar área
- Passos: 1. Selecionar uma área. 2. Clicar Apagar com `edtQa` vazio.
- Obtido: o diálogo real abre e o app deixa de responder ao MCP de QA, sem timeout nem cancelamento. Pode ser só limitação do harness, mas no modo QA o certo seria recusar ou cancelar quando o campo está vazio, em vez de bloquear.

## MÉDIO

### [MÉDIO] Área filha pode ficar desenhada fora da mãe
- Passos: 1. Criar a área "Sub ✓ çã", que nasce em (0,768). 2. Escolher "Dentro de: Cadastros" e Salvar.
- Obtido: na lista ela aparece dentro de Cadastros (nível 1), mas no diagrama continua em (0,768), longe da mãe (361..968 × 0..708). A área não é movida para dentro nem a mãe cresce.
- Evidência: `02-sub-fora-da-mae.png`

### [MÉDIO] Redimensionar uma área filha desfaz o aninhamento em silêncio
- Passos: com a Sub ainda filha de Cadastros (mas fora dela, ver acima), rodar `tamanho_area r:4` com (-500,0).
- Obtido: o tamanho é limitado a 180×90 (ok), mas `mae` vira null sem nenhuma mensagem.

### [MÉDIO] Valores absurdos de posição e tamanho são aceitos
- Passos: `tamanho_area r:4` com (99999999,1e12) e depois `mover_area r:4` com (-1e15,1e15).
- Obtido: os valores são limitados a 20000×20000 e à posição (-20000,20000). O diagrama fica sem uso até clicar em Organizar. Não quebra, mas a área gigante fica sem tabelas e cobre a tela.

## BAIXO
1. O combo "Dentro de" lista a própria área. Escolher a si mesma ou criar um ciclo (Cadastros dentro de Sub, que já é filha de Cadastros) mostra a mesma mensagem: "Uma área não pode ficar dentro dela mesma". No caso do ciclo, a mensagem é imprecisa. Depois da recusa, o combo continua mostrando o valor recusado.
2. Lista de tabelas: com a área recolhida (▸), as tabelas dela continuam listadas embaixo. Notei também `pesagem` marcada como selecionada sem que eu a tivesse escolhido.
3. Com o filtro "Só: Cadastros" e a área recolhida, o diagrama mostra só o card, e o status diz "0 tabela(s) na visão de 10". Seria melhor abrir a área ou avisar.
4. O status junta a mensagem velha com a nova ("Área Cadastros recolhida. · Manejo Animal ... 0 tabela(s)...").

## O que funcionou (áreas)
- Nome repetido, também com caixa diferente ("cadastros"), nome vazio ou só com espaços e nome com mais de 80 caracteres são recusados com mensagem clara. Acentos e emoji (✓ çã) são aceitos.
- A cor é validada (`vermelho` e `#12345` são recusados).
- Arrastar uma área leva junto as tabelas e as áreas filhas.
- Recolher vira um card "Cadastros · 5 tabela(s) · área recolhida" e as ligações vão para o card (`04-recolhida.png`). Abrir restaura tudo.
- Tabela solta fora sai da área; solta dentro de outra entra. As contagens e as mensagens batem, e a área pequena cresce para caber a tabela (`06-raca-na-sub.png`).
- O filtro "Só: Movimentação" mostra só as 4 tabelas e as 4 ligações internas.
- O visual no tema escuro é legível. A cor translúcida e a borda das áreas estão boas. Nas capturas, nenhuma linha cobre o título de uma área.

## Bugs da rodada 1
Não foi possível retestar nenhum, porque o app travou no diálogo. Ficam todos como **não retestados**. A única observação indireta é que existe agora um `splLateral` (Splitter) na árvore, o que sugere painel lateral redimensionável (r1 MÉDIO "janela estreita"), mas não testei.

## Não testado
Os bugs da r1, os testes "Enviar escolhidas" e multi-seleção, propostas `nova_area`/`mover_tabela` e o diff, o MCP `listar_areas`/`propor_areas`, as visões misto e fluxo com áreas, o passo a passo, o Importar, Apagar área com tabelas e os diálogos (Novo/Renomear/Aceitar).

## Estado deixado
Área "Sub ✓ çã" criada, com `raca` dentro (saiu de Cadastros). O layout foi reorganizado. Há um diálogo de confirmação aberto.
