# QA Fluxos — rodada 1 (2026-12-29)

Teste às cegas, só pelo MCP de QA (ui_* e qa_fluxos), com o app já rodando, sem ler código.
Evidências: `docs/qa/evidencias-fluxos-r1/`.

Resumo: CRÍTICO 0 · ALTO 4 · MÉDIO 9 · BAIXO 12

---

## ALTO

### [ALTO] Remover o PK de uma tabela apaga em silêncio operações de ações e deixa FK órfã
- Onde: Detalhes > editar campos da tabela
- Passos: 1. Clicar na tabela `raca`. 2. Trocar os campos para `nome varchar(60)` / `especie varchar(30)` (tirar `id`). 3. Salvar tabela. 4. Abrir a ação "Cadastrar novo animal".
- Esperado: bloquear (ou avisar), porque `animal.raca_id fk=raca.id` e a ação usam `raca.id`.
- Obtido: grava sem aviso. A ação perde a linha `SELECT raca.id` (passa de 4 para 3 tabelas) e a visão ATF de 7 para 6 tabelas. `animal.raca_id` continua com `fk=raca.id`, que agora aponta para um campo que não existe (a mesma FK é recusada quando se cria um campo novo). Pôr o `id` de volta **não** devolve a operação apagada, ou seja, há perda de dados.

### [ALTO] Renomear uma tabela não atualiza a FK que aponta para ela mesma
- Onde: Detalhes > editar tabela `animal`
- Passos: 1. Visão Tabelas (12 ligações). 2. Renomear `animal` para `animais` e salvar. 3. Ver os campos.
- Esperado: `mae_id fk=animais.id`.
- Obtido: as FKs de outras tabelas e as ações são atualizadas, mas `mae_id` continua `fk=animal.id`, que não existe mais. A ligação some (12 vira 11) e não aparece erro.

### [ALTO] Os botões que abrem diálogo não fazem nada: Apagar ação/tabela, Aceitar/Recusar proposta, Novo projeto, Renomear projeto
- Onde: Ações e fluxos, Detalhes, Propostas, barra do topo
- Passos: 1. Selecionar a ação "Ação teste" (sem uso) e clicar Apagar. 2. Criar a tabela `qa_temp`, selecionar e clicar Apagar. 3. Na aba Propostas (visível), selecionar #1 e clicar Aceitar ou Recusar. 4. Preencher o campo "QA: texto para os diálogos" com "ProjQA2" e clicar Novo projeto ou Renomear.
- Esperado: a ação acontece ou aparece uma confirmação.
- Obtido: nada muda, nenhum toast, nenhum diálogo visível na captura, e a barra de status continua com a mensagem velha. Os botões estão `enabled` e visíveis. Todas as propostas continuam "pendente". Não consegui separar bug do app e limitação do harness de diálogos: é preciso conferir com um clique manual.
- Efeito: aceitar/recusar e apagar ficaram sem teste.

### [ALTO] Ligar o MCP na UI não vale para o `--mcp-fluxos`
- Onde: aba MCP
- Passos: 1. Marcar "MCP do Fluxos ligado". O checkbox fica true, o texto muda para "Ligado..." e a auditoria registra `ligar_mcp`. 2. Rodar o comando do JSON mostrado (`.../bin/aura_fetch_fluxos --mcp-fluxos`) e mandar um JSON pela stdin.
- Esperado: o servidor MCP responde.
- Obtido: "O MCP do Fluxos está desligado. Ligue em Fluxos → MCP no AuraFetch." e exit 2. Pode ser que o app de QA use outro diretório de dados. Mesmo assim, a UI diz ligado e o binário indicado diz desligado. Desliguei de novo no fim.

## MÉDIO

### [MÉDIO] Ligações diferentes se sobrepõem em trechos longos
- Onde: visões misto, tabelas, fluxo
- Obtido (pelos pontos do `estado`):
  - misto: "Cadastrar novo animal INSERT animal" e "Trocar de lote UPDATE animal" usam o mesmo x=1083 por 143 px.
  - misto: FK `movimentacao.lote_origem_id` e "UPDATE animal" usam o mesmo trecho por 90 px.
  - fluxo ATF: FK `animal.raca_id` e "passo 3 SELECT vacina" usam o mesmo x=239 por 55 px.
  - tabelas: `aplicacao_vacina.animal_id` e `movimentacao.animal_id` dividem y=45 por 37 px.
  - Ao todo: misto 33, tabelas 8, ATF 19, Venda 6 trechos colineares. Parte é convergência na mesma porta.
- Esperado: as linhas não se sobrepõem, como prometido.

### [MÉDIO] As linhas aparecem tortas ou em laço na tela
- Onde: Fluxo ATF, passo 2 (evidência `f1c.png`)
- Obtido: a linha verde tracejada de "2 · Registrar pesagem" até `pesagem` tem trechos visivelmente inclinados e faz um laço/zigue-zague antes de chegar ao card. A linha amarela e a verde chegam juntas no mesmo ponto. Os pontos que o `estado` devolve são ortogonais, então o problema está no desenho.

### [MÉDIO] Salvar a tabela troca a visão para "Fluxo: ATF"
- Passos: 1. Escolher a visão "Tabelas". 2. Clicar em `raca`, mudar a descrição e Salvar tabela.
- Esperado: ficar em Tabelas.
- Obtido: a visão vira `fluxo:1` (combo no índice 3) e a mensagem "Tabela gravada" é trocada pelo status genérico.

### [MÉDIO] Nome de tabela/ação repetido só com caixa diferente é aceito
- Passos: renomear `animal` para `LOTE` (já existe `lote`), ou salvar a ação "aplicar VACINA" com "Aplicar vacina" existindo.
- Esperado: recusar, como faz com "lote" e com "  lote  ". No PG, nomes sem aspas viram minúsculas e colidem. Os passos dos fluxos referenciam ações pelo nome, que fica ambíguo.
- Obtido: grava.

### [MÉDIO] Proposta ignora em silêncio chaves desconhecidas e a FK do campo
- Passos: criar a proposta `[{"tipo":"novo_campo","tabela":"pesagem","campo":{"nome":"q","tipo":"integer","fk":"naoexiste.id"}}]` (vale também com `xpto`, `ref`, `referencia`...).
- Esperado: validar a FK ou recusar chave desconhecida.
- Obtido: a proposta é criada como "novo campo pesagem.q integer", sem FK. Na `nova_tabela brinco_eletronico`, o `animal_id` com `fk` não gera ligação no "como vai ficar" (continuam 12). Não há como saber o formato da FK: o exemplo de JSON não mostra.

### [MÉDIO] Proposta "nova_tabela" sem campos é aceita
- Passos: `[{"tipo":"nova_tabela","tabela":"vazia","campos":[]}]`.
- Esperado: o mesmo erro do editor de tabela ("A tabela precisa de pelo menos um campo").
- Obtido: a proposta #1 é criada.

### [MÉDIO] Porta inválida no Importar não é validada
- Passos: Importar > porta `abc`, `0`, `-1` ou `70000` > Importar tabelas.
- Esperado: "porta inválida".
- Obtido: tenta conectar e mostra "O servidor recusou a conexão nessa porta".

### [MÉDIO] Arrastar deixa um card em cima de outro e aceita qualquer coordenada
- Passos: `arrastar t:raca` para cima de `t:animal`, e depois para (-99999,-99999).
- Obtido: os cards ficam sobrepostos e as ligações entre eles somem por baixo (`drag1.png`). Com a coordenada extrema, o Enquadrar vai a 10% e fica ilegível. Depois, Organizar recupera.

### [MÉDIO] Janela estreita (820 px) deixa o diagrama inutilizável
- Obtido (`small.png`): o painel lateral fixo ocupa mais da metade, o diagrama fica com cerca de 320 px, a aba "Detalhes" some, o texto do checkbox do MCP e o JSON de config ficam cortados.

## BAIXO

1. **Mensagem com gênero errado:** "Dê um nome **ao** tabela", "O nome **do** tabela ... só pode ter letras" (também nas propostas).
2. **Tipo de campo não é validado:** `x tipoinventado`, `v varchar(-5)` e `w integer default=` (vazio) são gravados.
3. **Operações duplicadas são aceitas:** a ação aceita a mesma operação duas vezes (`INSERT animal.sexo` x2) e também lista de operações vazia (fica "0 tabela(s)"). O fluxo aceita 0 passos.
4. **Hover em `animal.id` não destaca a auto-ligação:** a `mae_id → id` (ligação 2) fica de fora. Focam 3, 7, 10, mas não 2.
5. **Busca sem resultado mantém o destaque anterior:** com "xyz", "%" ou vazio, os nós em foco continuam os da busca passada. Busca vazia mantém o texto "0 card(s) com "%"". Depois de centralizar, o rótulo de zoom fica em 52% com a tela visivelmente maior (`busca.png`).
6. **Mensagens de JSON inválido vêm em inglês (serde):** "invalid type: map, expected a sequence", "unknown variant", "missing field". Com `{` incompleto, o erro diz "map" em vez de "JSON incompleto".
7. **Status perde o retorno das ações:** várias ações ("Proposta #6 criada", "Proposta #1 criada", salvar tabela) mostram o status genérico em vez da confirmação. Já erros velhos ("Já existe um item com esse nome.", "O servidor recusou...") ficam na barra mesmo depois de outras ações.
8. **Resultado velho do Importar:** depois de uma falha de conexão, uma nova tentativa que falha na validação ("Diga o nome do banco", "Host inválido") deixa o rótulo da aba com o erro de conexão antigo.
9. **Porta sugerida errada no MySQL:** ao escolher MySQL/MariaDB, o placeholder da porta continua 5432 (o esperado é 3306).
10. **Abas laterais transbordam:** com "Propostas (11)", "Detalhes" fica cortada à esquerda e "MCP" sai da área visível (`imp.png`).
11. **Comparação lado a lado difícil de ler:** fica ligada ao sair da aba Propostas. No lado a lado, os cards são cortados na borda de cada metade e ficam ilegíveis em 26% depois de Enquadrar. A tabela nova (verde) não aparece no "como vai ficar" sem pan (`cmp1e.png`). Na sobreposta, a tabela nova aparece esmaecida pelo foco anterior (`cmp2e.png`). O campo removido (riscado vermelho sobre fundo vermelho) tem pouco contraste (`zc.png`).
12. **Texto da proposta truncado:** o detalhe da proposta e a config do MCP ficam num editor de código sem quebra de linha e com minimapa, e as linhas são cortadas ("1. nova tabela brinco_e…"). A auditoria termina cada linha com " · " vazio.

## O que funcionou
- As 5 visões (misto, tabelas, todos os fluxos, um fluxo) mostram as tabelas certas. O fluxo esmaece as tabelas fora dele.
- Hover em FK destaca a ligação e as duas tabelas. "sair" limpa o destaque. Nó ou campo inexistente dá erro claro.
- O passo a passo respeita os limites (Anterior e Próximo desabilitam nas pontas). Tocar/Parar e Limpar funcionam.
- Validações do editor: campo duplicado, FK para tabela ou campo inexistente, nome inválido, mais de 120 caracteres, tabela sem campos, ação ou fluxo com nome repetido, passo com ação inexistente, operação com verbo inválido.
- Salvar layout persiste e Organizar refaz. Nenhuma ligação passa por dentro de um card (checado geometricamente nas 5 visões e depois de arrastar).
- O MCP vem desligado por padrão e com o binário desligado sai com exit 2 e mensagem clara. A auditoria registra ligar e desligar.

## Não testado
- Aceitar/recusar propostas e apagar projeto/tabela/ação/fluxo: os botões não responderam pelo harness (ver ALTO acima).
- Zoom pela roda e pan com o mouse (o harness só oferece estado, clique, hover e arraste de card).
- Importação real de PG/MySQL (não há banco disponível).
- O MCP stdio ligado, ou seja, as ferramentas da IA e as propostas com origem "mcp" (o binário sempre respondeu desligado).
- Animação visual do passo a passo (só o estado foi conferido).
- Foco por teclado (Tab).

## Estado deixado no projeto de exemplo
Não consegui apagar o que criei: a tabela `qa_temp`, a ação "Ação teste ✓ çãõ", as propostas #1–#11 (todas pendentes) e a descrição de `raca`, que ficou "Raças teste". O layout da visão Tabelas foi reorganizado. O MCP foi desligado. "Recriar exemplo" não foi usado.

## Sugestões de UX
- Pedir confirmação e mostrar o impacto ("usado por 3 ações e 2 FKs") antes de remover campo ou tabela, em vez de apagar operações em silêncio.
- Colocar um exemplo completo de JSON de proposta, cobrindo os 5 tipos e a FK, no placeholder ou numa ajuda.
- Ao entrar na comparação, enquadrar automaticamente as tabelas alteradas.
- Deixar o painel lateral redimensionável/recolhível e fazer as abas rolarem ou quebrarem linha.
- Mostrar os toasts de sucesso/erro em vez de só a linha de status, que é sobrescrita.
