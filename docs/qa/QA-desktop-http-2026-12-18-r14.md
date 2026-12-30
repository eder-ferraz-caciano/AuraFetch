# QA desktop: cliente HTTP, rodada 14 (2026-12-18)

Teste às cegas pelo MCP `ui_*` (127.0.0.1:7360). O app (PID 1002083, release) já estava rodando e não foi reiniciado. Usei só um servidor local, HTTP/WS em 127.0.0.1:47330, que foi encerrado no fim.
Scripts e evidências estão em `/tmp/claude-1000/s/589858393844/scratchpad/r14/`, e o log das chamadas em `scratchpad/r14-steps.log`.

## Veredito
**Aprovado com ressalvas.** O Runner é sólido: login → token → perfil funciona, e as extrações, asserções, repetir, intervalo, parar na falha, Parar, 100 passos e o export 0600 estão corretos. O parser rejeita entradas hostis com "Linha N: …" claro. Não houve panic nem travamento.
Todos os achados da r13 foram corrigidos, exceto os hints de posição da janela.
Ficam **3 MÉDIO** novos:
1. Exportar e reimportar reconverte os scripts e duplica os passos.
2. Um nome repetido na mesma pasta não tem como ser usado.
3. Rodar é ignorado em silêncio enquanto outro Runner roda.

Há também **1 MÉDIO de layout** em 760 px e vários BAIXO.

## Regressão (r13)
| # | Achado r13 | r14 | Observação |
|---|---|---|---|
| M | Trocar de item derruba o WS | **Corrigido** | WS1 conectado → GET (envia 200) → volta: segue "✔ Conectado", e as mensagens anteriores continuam lá. "dois" chega ao servidor. O GET não herda o status do WS. Conectar WS2 fecha WS1 (1 close), como a nota descreve |
| B | A resposta HTTP some ao trocar de item | **Corrigido** | Perfil 200 → Arr → Perfil: o status e o corpo se mantêm |
| B | "&" some na linha de erro | **Corrigido** | `lblAviso`: "…sem-esquema/x?a=1&b=dois não começa com http://…" |
| B | Pasta inexistente no export diz "arquivo" | **Corrigido** | "a pasta "…/naoexiste" não existe". `/proc` dá "sem permissão para gravar na pasta "/proc"" (testado no export do relatório) |
| B | Cancelar a substituição deixava "✔ Exportado" | **Corrigido** | Não → o aviso fica vazio |
| B | Mensagem do TLS em inglês | **Corrigido** | wss numa porta HTTP: "O servidor não respondeu TLS nessa porta (é ws:// ou http://?)." |
| B | Erro de sintaxe do script | **N/A** | Os scripts saíram |
| B | Janela no canto | **Corrigido** | XTranslateCoordinates dá 1120,375 numa tela de 3440×1440, ou seja, centralizada (o início e o fim batem) |
| B | `WM_NORMAL_HINTS` −599,−399 | **Não corrigido** | Continua `user specified location: -599, -399`. O log diz "janela reaberta pelo X11: **Canto** em 1120,338" (o rótulo "Canto" está errado) |
| B | O export não diz qual workspace | **Corrigido** | "✔ Exportado workspace "R14 Postman" (12 requisições) em …" |
| — | CA do sistema / `SSL_CERT_FILE` | Não testado | Exigiria reiniciar o app ou `sudo trust` |

## Runner: o que passou
- **Fluxo de login:** `token = json $.token -> ambiente` no Login, e Perfil com `Bearer {{token}}` → 200, `{"ok":true}`. Sem ambiente ativo, vai para "Globais (sem ambiente ativo)", e o passo seguinte mostra "⚠ sem valor: token" (ótimo).
- **Extrações:** número, string com emoji, array (`["a","b"]`), `tags[1]`, booleano, null, negativo, objeto (truncado com … no relatório e inteiro na variável), `$[1].x[0]`, `$[1]["x"]`, status e header (sem diferenciar maiúsculas). Para um caminho ou header inexistente, o índice 9 ou uma resposta não JSON, aparece "⚠ x: nada para extrair". Os escopos ambiente, global e pasta gravam no lugar certo. `$[*]` dá "use [0] ou ['campo']".
- **Asserções (23):** status `=`/`!=`, json `=` (tipado: `7` ≠ `"7"`), `<`, `contém` em string e array, `existe`, header `=`/`contém`/`existe`, e `tempo < 800ms|1s`. O detalhe "(veio …)" é claro. Numa resposta não JSON: "a resposta não é JSON".
- **Repetir/intervalo:** com `repetir 3` e `intervalo 300ms`, 6 passos levam 1,5 s, marcados [1/3]…[3/3]. `intervalo 1,5s` também funciona. Limites: 0, 1001, −1, abc, 601s, −5ms e 5min são rejeitados com a faixa válida. 0ms é aceito.
- **Parar na falha:** para no 401, e a iteração 1/3 não continua.
- **Parar:** com 20×500 ms, para em 0,3 s com "■ Parado: 8 de 8…", e o servidor não recebe mais nada. Trocar de item e voltar durante a execução mantém "Parar / Rodando…".
- **100 passos** (Login/Perfil/Arr/Txt, com asserção e extração): 100/100 em 0,5 s, relatório de 11,6 KB e 106 variáveis de pasta.
- **Export do relatório:** JSON bem estruturado (runner, duracao_ms, resultados, assercoes…), com 0600. Pede confirmação para substituir. Pasta inexistente, /proc e diretório dão mensagens claras.
- **Entradas hostis:** vazio, só comentário, `passo ` sem nome, passo inexistente, destino "marte", nomes `x y`/`{{x}}`/vazio, `[` sem `]`, índice de 20 dígitos, operador `~` ou `>`, asserção ou extração fora de passo, `; rm -rf /`, CRLF, TAB e `PASSO` maiúsculo. Todos dão um erro "Linha N" claro ou rodam corretamente. `<script>` e 100 000 caracteres numa variável não quebram nada.
- **Importação do Postman:** 6 de 10 linhas do Login foram convertidas (environment.set, expect code equal, have.status, responseTime below, headers.get → global e aurafetch.setEnv). Os casos complexos (`if`, `pm.test` com laço, `sendRequest`, `eval`, `responseBody`) ficam em `# não convertido:`, e o Console avisa "N de M linhas convertidas". A pasta com prerequest mostra a faixa de aviso.
- **Workspace:** o Runner do workspace aceita `Pasta / Nome`, e o combo usa o caminho quando o nome repete.

## MÉDIO

### [MÉDIO] Exportar e reimportar reconverte os scripts antigos e duplica os passos no Runner
- Onde: Exportar/Importar (AuraFetch JSON) → aba Runner da pasta.
- Passos:
  1. Importar um Postman com scripts (a pasta Fluxo fica com os passos convertidos).
  2. Editar o Runner da pasta para 2 passos próprios.
  3. Exportar o workspace e importar o arquivo exportado.
- Esperado: o Runner reimportado é igual ao exportado. Os scripts antigos, que já foram convertidos, não são convertidos de novo.
- Obtido: o cabeçalho "# Convertido dos scripts antigos…" aparece em cima do texto do usuário, e são **acrescentados** de novo todos os passos convertidos (Login, Perfil…P401, Login dup, cerca de 30 linhas). Rodar executa tudo em dobro. O Console repete os 4 avisos "N de M linhas convertidas", e o resumo diz "4 itens ficaram de fora ou mudaram". A cada ida e volta o texto cresce.
- Evidência: `r14/exp/ws.json` (tem `setupScript` e `runner` juntos) e a saída do memRunner em `r14-steps.log` (08:56).
- Provável causa: a importação converte `setupScript` e os scripts das requisições sempre, mesmo quando o campo `runner` já existe. O export continua gravando os scripts antigos.

### [MÉDIO] Duas requisições com o mesmo nome na mesma pasta não podem ser usadas no Runner
- Onde: aba Runner (pasta e workspace).
- Passos:
  1. Em Fluxo, duplicar Login e renomear a cópia para "Login" (o app permite).
  2. Escrever `passo Login`, ou `passo Fluxo / Login` no workspace.
- Esperado: um jeito de desambiguar, ou o app impede o nome repetido.
- Obtido: "Linha 1: "Login" é ambíguo (2 requisições); use o caminho, como "Login"." No workspace: "…use o caminho, como "Fluxo / Login"", que é exatamente o que foi escrito. O combo "Inserir passo" lista "Login" duas vezes e insere um passo que não roda.
- Evidência: `r14-steps.log` (08:54).

### [MÉDIO] Rodar é ignorado em silêncio enquanto outro Runner está rodando
- Onde: aba Runner.
- Passos:
  1. No workspace, rodar `repetir 10 / intervalo 500ms / passo Fluxo / Login`.
  2. Abrir a pasta Fluxo → Runner. O botão mostra "Rodar", e não "Parar" nem desabilitado.
  3. Clicar em Rodar.
- Esperado: o botão desabilitado ou uma mensagem como "Já há um Runner rodando em "R14 Postman"".
- Obtido: nada acontece. Não aparece toast, o rótulo não muda, o relatório fica vazio e o servidor não recebe nenhum `/txt`. Parece que o botão está quebrado.

### [MÉDIO] Em 760×640 o combo "Inserir passo" cobre o botão Relatório, e o resumo some
- Onde: aba Runner com a janela em 760×640.
- Obtido: `cmbRunnerPasso` ocupa x 430–650 e `btnRelatorio` começa em 605 (45 px de sobreposição). `lblRunner` fica com largura **0**, e o resumo só aparece no toast. Com a faixa de aviso, o editor fica com 145 px (cerca de 7 linhas).
- Evidência: `r14/runner760.png` (comparar com `r14/runner1200.png`).

## BAIXO
- **Passos com 5xx ou 401 e sem asserção contam como "ok":** "✔ 7 de 7 passos ok" com Erro500 → 500 e P401 → 401. A tela de requisição marca esses status com ✖. Sugestão: ⚠ ou ✖ por padrão.
- **`espera json $.user.nulo existe` falha** com "(veio null)", embora a chave exista.
- **`definir` fora de passo** grava a variável, mas não aparece no relatório. Dentro de um passo aparece. A ordem das linhas "→" também não segue a ordem do texto (o `definir fixo` aparece antes do `token`).
- **`$..token` (descida recursiva) é aceito em silêncio** como `$.token`. `json token` sem `$` também é aceito.
- **`passo Login # comentário`** falha ("não achei a requisição "Login # comentário""). Comentário no fim da linha não é suportado, e a mensagem não diz isso.
- **Parar na falha** não informa que parou nem quantos passos deixaram de rodar ("✖ 1 de 2 passos ok…").
- **O clique duplo em Rodar** inicia e para na hora ("■ Parado: 1 de 1"), sem nenhum anti-repique.
- **O botão Relatório numa pasta que não rodou** exporta o relatório de **outra** pasta: Complexa gerou `vazio.json` idêntico ao de Fluxo, com `"runner": "Fluxo"`.
- **Caminho relativo no campo QA** (`rel.json`) grava na pasta de trabalho do app, que é a do projeto (`AuraFetch/desktop/rel.json`). Movi o arquivo para `r14/exp/rel-relativo-movido.json`. Um caminho **vazio** mantém o "✔ Relatório salvo em …" antigo, sem retorno (B8 da r11).
- **A conversão não pega `pm.expect(pm.response.text()).to.include(...)`**, embora a nota diga que "include" é convertido.
- **A faixa de aviso só aparece para script de pasta.** Complexa, cujo script de requisição não teve nenhuma linha convertida, não mostra faixa.
- **O log do WS1 mostra "Conectando em …"**, que é do WS2, e não explica que fechou porque outro WS conectou.
- **O editor desenha `!=` como a ligadura "≠"** (`runner1200.png`, linha 5). O usuário pode achar que deve digitar ≠.
- **U+202E (RTL override) do texto vai cru** para o relatório e inverte a exibição.
- **Hints de janela −599,−399** e o rótulo "Canto" no log de inicialização (veja a regressão).
- **Durante a execução** o rótulo mostra só "Rodando…", sem progresso (por exemplo 8/20).

## Smoke
- HTTP: acento e emoji na query, /big com 5,7 MB em 56 ms, redirect, 401/500 com ✖, PNG, binário ("use Salvar…"), HTML sem execução e /slow com Cancelar → "Cancelado.". Todos OK.
- WS: ecoa "um 🚀" e "dois". Desconectar envia o close.
- Exportar e importar o JSON do AuraFetch: OK, a não ser pelo MÉDIO acima. Reimportar cria "R14 Postman (2)".
- GraphQL: não reexecutado nesta rodada (só confirmei que o POST e o Body existem).

## Panics, janela e memória
- **Panics:** 0 no `aurafetch-qa14.log` no início e no fim. O log tem 4 linhas, todas da inicialização (o fallback Wayland → X11).
- **Janela:** 0x600004 com origem 1120,375 em 3440×1440 (centralizada) no início e no fim. Hints −599,−399.
- **RSS:** 75 980 KB com 41 s de uptime e 128 704 KB no fim (7 min 44 s), depois de /big (5,7 MB), 100 passos e 2 importações. Está dentro da faixa medida na nota (133–141 MB com JSON grande).

## Não testado
- CA do sistema, `SSL_CERT_FILE` e `sudo trust anchor` (exigiriam reiniciar o app ou mudar o sistema).
- Parar durante um passo lento de 30 s (a nota diz que o Parar age depois do passo em andamento).
- GraphQL de ponta a ponta, teclado (Tab), tema escuro e o tema claro nesta rodada.
- Uma coleção real do Postman, porque usei uma sintética.

## Sugestões de UX
- Marcar no JSON exportado que os scripts já foram convertidos (ou não exportar mais `setupScript`/`event`) para a reimportação ser idempotente.
- Desabilitar Rodar (com uma dica de onde está rodando) quando houver outro Runner ativo, e mostrar o progresso "8/20".
- Em larguras pequenas, quebrar o `pnlRunnerTopo` em duas linhas ou encolher o combo para o resumo caber.
- Aceitar `# comentário` no fim da linha, ou dizer que não é suportado.
- Deixar o export do relatório só para a pasta que rodou ("Rode o Runner primeiro").
- Desligar as ligaduras no editor do Runner.
