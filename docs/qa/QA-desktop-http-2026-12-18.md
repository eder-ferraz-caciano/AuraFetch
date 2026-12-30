# QA: cliente HTTP do desktop (rodada 11), 2026-12-18

Testei às cegas, pelo MCP de QA (`ui_*`), contra servidores próprios em 127.0.0.1:47311. Esses servidores cobriam eco, 5,7 MB, binário, PNG, HTML, lenta (40 s), redirect, 401, 5xx, login, GraphQL e eco de WebSocket. Não houve tráfego para a internet. A exceção é a tentativa de `fetch` do script para 10.255.255.1, um endereço não roteável, que expirou como esperado.

- 1ª abertura (PID 832787, com Wayland): travou. Veja o primeiro achado.
- 2ª abertura (com `env -u WAYLAND_DISPLAY`): RSS de 79 MB ao abrir, 94 MB no início dos testes, 115 MB depois de 5 respostas de 5,7 MB (estável) e 127 MB no fim. Houve 0 panics, e `aurafetch-qa11b.log` ficou com 0 bytes.
- Não houve screenshots: o MCP não tem essa ferramenta e o `import` do X falhou. As evidências são as saídas dos scripts em `/tmp/claude-1000/s/589858393844/scratchpad/r11/` (t1.py…t11.py, lay.py, srv.log) e o `r11-steps.log`.

## ALTO

### [ALTO] Com o Wayland sem responder, o app fica preso para sempre, sem prazo, sem cair para X11 e sem log
- Onde: na inicialização (é do app ou do Aylis).
- Passos: 1. Abrir com `WAYLAND_DISPLAY` definido enquanto o compositor não responde. 2. Chamar qualquer `ui_*`.
- Esperado: depois de um prazo, cair para X11 (Xwayland) ou registrar um erro claro no log.
- Obtido: "o app não respondeu a tempo" em todas as chamadas por mais de 6 minutos. A thread principal fica em `poll_schedule_timeout`, o log fica vazio e a RSS parada em 58,7 MB. Com `env -u WAYLAND_DISPLAY` o app funciona, e por isso o achado foi rebaixado de CRÍTICO para ALTO.
- Evidência: `scratchpad/r11-steps.log` (primeiras entradas).

### [ALTO] "Excluir" não apaga requisição nem pasta
- Onde: barra da coleção, botão de lixeira (`btnExcluir`).
- Passos: 1. Selecionar a requisição "$(rm" (ou a pasta "Pasta QA ção 😀"). 2. Clicar em Excluir, uma ou duas vezes, ou apertar Delete na árvore.
- Esperado: o item sai da árvore, com ou sem confirmação.
- Obtido: a árvore continua com 20 itens. Não aparece toast, nada vai para o Console e o status não muda. Nenhum form ou painel novo aparece no `ui_tree`.
- Ressalva: se o app abre uma confirmação nativa do sistema, o MCP não a enxerga. Mesmo assim, nada aparece dentro do app.

### [ALTO] Clicar várias vezes em Enviar dispara várias requisições, e não dá para cancelar a lenta
- Onde: botão Enviar.
- Passos: 1. URL `http://127.0.0.1:47311/slow` (o servidor responde em 40 s). 2. Clicar em Enviar 3 vezes seguidas.
- Esperado: o botão vira "Cancelar" ou fica desativado enquanto envia, e um clique dispara só uma requisição.
- Obtido: o servidor recebeu 3 requisições. O botão continua "Enviar" e ativado, e não existe nenhum jeito de cancelar: só resta esperar os 30 s até o erro "Sem resposta em 30 s". Com POST isso duplica escritas.

## MÉDIO

### [MÉDIO] O status do topo da resposta fica velho quando o envio falha antes de sair
- Passos: 1. Enviar algo que dá 200. 2. Provocar um erro de validação, como corpo Binário sem arquivo, variáveis GraphQL `{quebrado` ou a URL `127.0.0.1:47311/echo` sem esquema.
- Esperado: o status mostra o erro.
- Obtido: o status continua "✔ 200 OK · … B" da resposta anterior. O erro só aparece na aba Console, e o usuário pensa que enviou. Reproduzi nos 3 casos.

### [MÉDIO] Um header com acento derruba a requisição, e a mensagem sai em inglês
- Passos: Headers `X-Acento: ção`, ou Auth Bearer com o token `tok ção`. Enviar.
- Obtido: "✖ Falha na requisição: Bad Header: invalid header 'X-Acento: ção'". A requisição não sai.
- Esperado: uma mensagem em português que aponte a linha e o motivo (o valor tem caracteres fora de ASCII), ou que o app codifique o valor.

### [MÉDIO] Em 760×640 o campo de URL fica estreito demais
- Onde: no painel da requisição.
- Obtido: `edtUrl` fica com 152 px de largura, entre o método (110 px) e o Enviar (110 px). Uma URL típica mostra só uns 15 caracteres. O `lblStatus` tem 172 px e corta "Enviando GET http://…". Nenhum controle sai da janela, e os painéis de pasta e de workspace ficaram corretos.
- Sugestão: deixar recolher a coleção, que tem 230 px fixos, ou deixar o método mais estreito.

## BAIXO

- **Content-Type no GET:** uma requisição nova já vem com `Content-Type: application/json` e `Accept: application/json` nos Headers, então o GET sem corpo manda Content-Type.
- **Credencial na URL:** `http://user:pw@host/` é enviada sem `Authorization`, e a credencial da URL é ignorada em silêncio.
- **Mensagem com URL vazia:** a mensagem fica "A URL  não começa com http://…", com espaço duplo e sem dizer que a URL está vazia. O status não muda.
- **cURL com URL ftp:** `curl -X GET ftp://x/y` cria a requisição com a URL ftp, e o erro só aparece ao enviar.
- **Prefixo errado nos erros de rede do script:** os erros de rede de `fetch` no script aparecem como "Erro de tipo: Sem resposta em 30 s…".
- **Variáveis sem ambiente:** com "Sem ambiente", `aurafetch.setEnv` e `pm.environment.set` gravam nas Globais. A mensagem avisa ("Variável global…"), mas o Postman falharia ou avisaria antes.
- **Precedência de variáveis:** a variável da pasta vence a do ambiente (`rota`: pasta=echo, ambiente=env, resultado /echo). No Postman o ambiente vence a coleção. Vale documentar.
- **Histórico sem confirmação:** "Limpar histórico" apaga as 29 entradas sem confirmar.

## O que passou
- **Métodos:** GET, POST, PUT, PATCH e DELETE ok. Params com acento e `&=?` saem codificados, e `#` vira comentário.
- **Corpos:** JSON (com emoji e também inválido, que vai como está), urlencoded, form-data (inclusive `@arquivo`), GraphQL com variáveis e Nenhum.
- **Auth:** Bearer, Basic (com `:` e `@`), API Key no header e na query (o valor sai codificado), OAuth2, Nenhuma e Herdar. O campo 2 tem a propriedade `password`.
- **Herança:** pasta → subpasta → requisição herda auth, headers e variáveis. A subpasta sobrepõe o que vem de cima, e o header da requisição vence o da pasta. O rótulo "Herdando da pasta: …" está correto.
- **Variáveis:** ambiente, globais e `{{indef}}`, com aviso no Console ("Sem valor: {{indef}}…"). O valor vai literal.
- **Histórico:** registra 200 e erro, e o duplo clique abre a requisição. O Console mostra ambiente, ▶ e ◀.
- **Código gerado:** cURL, fetch e Python ok, inclusive o escape de `'` no cURL. As variáveis aparecem resolvidas.
- **Importar cURL** (painel inline): `-X`, `-H`, `--data-raw`, `-d`, `-F`, `-u`, Bearer, continuação com `\` e `--compressed`/`-k`/`-L`/`-o` ignorados. Entradas malformadas dão mensagem clara (aspas sem fechar, sem URL, não começa com curl).
- **WebSocket:** conecta, faz eco de acento/emoji/300 caracteres e desconecta. Porta fechada e URL http dão mensagem clara.
- **Robustez:** redirect seguido, 401, 500, 502 e 503 marcados com ✖. O binário mostra um aviso para Salvar, o PNG aparece como imagem e o HTML aparece como texto, sem executar. A resposta de 5,7 MB leva cerca de 50 ms, e a tela mostra 1,9 MB com aviso. Servidor caído e DNS dão mensagens em português. O CRLF na URL é removido (não há injeção de header), e `file:`, `ftp:`, `javascript:` e porta 99999 são recusados.
- **Scripts:** todas as APIs `aurafetch.*` e `pm.*` funcionaram, inclusive testes que passam e que falham. O login com `fetch` guardou o token, e `pm.sendRequest` funcionou. Erro de sintaxe e `throw` dão mensagem em português. `process`/`require`/`Deno`/`WebSocket` são `undefined`, e `fetch('file://…')` é recusado. A recursão é limitada. `while(true)` para em cerca de 10 s com uma mensagem clara, e estouro de memória para em cerca de 3,5 s. 5000 logs não travam. Não sobrou processo filho.
- **Gravação:** `workspace.json` é gravado com permissão 0600.

## Não testado
- Importar Postman v2.1 e workspace React, Exportar, corpo Binário e "Salvar resposta": os três usam diálogo nativo de arquivo. `edtArquivo` é só leitura, e o MCP não alcança o diálogo. Cliquei uma vez em Exportar: o app seguiu respondendo, nenhum arquivo foi gravado e não sei se abriu um diálogo na tela.
- "Abas" de requisições abertas: a tela não tem abas de requisição, só a árvore. Confirmar se isso é o esperado.
- O pedido fala em 7 tipos de corpo, mas a tela tem 6 (Nenhum, JSON, Form URL-encoded, Form-data, Binário, GraphQL). Não há texto cru, XML nem raw.
- Comparação visual com as outras telas, tema claro, foco por Tab e wss://.
- Digitar rápido numa árvore com 2000 itens.

## Sugestões de UX
- Trocar "Enviar" por "Cancelar" durante o envio.
- Confirmar ou desfazer o Excluir com um toast "Desfazer".
- O status deve refletir sempre o último envio, inclusive os erros de validação.
- Deixar recolher a coleção em janelas estreitas.
- Gravar no log uma linha de início com o backend gráfico usado.
