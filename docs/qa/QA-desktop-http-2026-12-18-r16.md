# QA desktop HTTP, rodada 16 (2026-12-18), curta e focada na r15

App já rodando (PID 1146560, janela 0x600004, X11 via fallback), dirigido pelo MCP em 127.0.0.1:7360. Dados de teste: coleção Postman "R16 QA" importada. O servidor local era o `srv.py` em 127.0.0.1:47350, encerrado no fim. Scripts e evidências ficam em `/tmp/claude-1000/s/589858393844/scratchpad/r16/`, e o log de passos em `/tmp/claude-1000/s/589858393844/scratchpad/r16-steps.log`.

## Regressão da r15

| Achado r15 | Resultado r16 |
|---|---|
| ALTO: editor GraphQL inutilizável | **Corrigido.** Em 1200×763, a query mede 464×149 e as variáveis 272×135, lado a lado. Em 760×640, a query mede 265×129 e as variáveis 150×115. O rótulo "Variáveis (objeto JSON)" não cobre o combo. O envio chega ao servidor com `{"query":…,"variables":{"id":"7"}}`. Evidências: `gql1200.png` e `gql760.png`. |
| Outros 7 tipos de corpo nos dois tamanhos | OK: o editor ocupa a largura toda, com 744×149 em 1200 px e 423×129 em 760 px. A exceção é o caminho do Binário, veja o BAIXO 2. |
| MÉDIO: Parar do Runner num passo lento | **Corrigido.** O passo Lento30 (30 s) foi parado e o botão voltou a "Rodar" em **0,30 s**. Resultado: "■ Parado: 1 de 1 passos ok… (2 passos não rodaram)". Não aparece mais falha de prazo. A resposta que chega depois é ignorada: 30 s mais tarde, o rótulo não mudou. Rodar de novo logo em seguida funciona. Três cliques rápidos não travam. Evidência: `parar-lento.png`. |
| BAIXO: "Tema esc…" cortado no tema claro | **Corrigido.** "Tema escuro" aparece inteiro em 1200 e 760 px, também com o Runner aberto (`temas.png`, `runner-claro.png`). |
| BAIXO: JSON profundo em inglês | **Corrigido.** "aninhamento fundo demais (mais de 128 níveis de [ ou {)". |
| BAIXO: erro do WS em inglês | **Corrigido.** "A conexão caiu: o servidor derrubou a conexão sem o fechamento do WebSocket." |
| BAIXO: `ws://` com GET | **Corrigido.** "Esta URL é de WebSocket (ws://): escolha WS no método." |
| BAIXO: variáveis GraphQL `[1,2]` | **Corrigido.** `[1,2]` e `"s"` são recusados com "precisam ser um objeto JSON". Com JSON inválido, aparecem a linha e a coluna. Nos dois casos nada é enviado. Vazio envia `{}`. |
| BAIXO: Senha sem grupo no stderr | **Corrigido.** A tela mostra "Marque ao menos um grupo de caracteres.", e o log não ganhou nenhuma linha. |
| BAIXO: memória com 8 × 5,7 MB | **Corrigido.** RSS de 109,7 MB antes, de 137 a 166 MB durante os envios e 165,8 MB depois dos 8 (173,9 MB ao reabrir todos). Só Big6 e Big7 guardam o corpo. Big0 a Big5 pedem para enviar de novo, veja o BAIXO 1. |

## Achados novos

### [BAIXO] A mensagem de resposta descartada termina numa vírgula
- Onde: HTTP, ao selecionar uma requisição antiga com resposta grande.
- Passos: 1. Envie /big (5,7 MB) em 8 requisições diferentes. 2. Selecione a primeira.
- Esperado: uma frase completa, sem tom de erro, por exemplo "ℹ Resposta de 5,7 MB não guardada para economizar memória. Envie de novo para vê-la."
- Obtido: "✖ A resposta (5,7 MB) não ficou guardada, para economizar memória: envie de novo,". A frase termina na vírgula, no status e no painel. O painel mostra "Não deu certo" com o ícone de erro, embora isso seja uma política do app e não uma falha.
- Evidência: `r16/big0.png`.

### [BAIXO] O caminho do corpo Binário fica estreito em 760 px
- Onde: HTTP > Body > Binário, com a janela em 760×640.
- Obtido: o campo do arquivo tem 97 px e mostra "Nenhum a…" (`r16/bin760.png`). Em 1200 px ele tem 418 px e não há problema. O arquivo escolhido fica ilegível na janela estreita.

### [BAIXO / UX] O relatório do Parar não nomeia o passo interrompido
- Obtido: o relatório lista só "✔ Login" e diz "(2 passos não rodaram)". O Lento30, que estava em andamento, não aparece.
- Sugestão: incluir a linha "■ Lento30 interrompido pelo usuário".

## Smoke rápido
- **HTTP:** GQL e /login com 200, e /big com 5,7 MB em cerca de 50 ms. `ws://` com GET é recusado com uma mensagem clara.
- **Runner:** login → token → perfil autenticado: "✔ 2 de 2 passos ok, 1 de 1 asserções ok". Um 401 sem `espera status` vira ✖ e o motivo aparece.
- **WebSocket:** conecta e o eco "olá 🚀" volta certo. Com um quadro de 70 KB, o servidor de teste derruba a conexão, e a mensagem sai em português.
- **Importar/exportar:** Postman importado, com aviso dos 3 itens convertidos. O export tem 19 requisições, permissão 0600, e a reimportação vira "R16 QA (2)". O reexport fica com o mesmo tamanho (90 141 contra 90 145 bytes; a diferença é o "(2)" no nome) e tem um só "passo Login", então não há reconversão. Arquivo inexistente e arquivo que não é JSON dão mensagens claras.

## Robustez
- **Panics:** 0 no início e no fim. O `aurafetch-qa16.log` tem 4 linhas, todas do fallback Wayland → X11 e da centralização.
- **RSS:** 79 976 KB aos 39 s, 109 700 KB aos 188 s e 158 340 KB no fim (246 s), depois dos 8 × /big.
- Nenhum travamento. O app não foi reiniciado.

## Veredito
**Sim, o app está pronto para uso pessoal diário.** Todos os achados da r15 (1 ALTO, 1 MÉDIO e os BAIXO) foram corrigidos e confirmados. Os achados novos são 3 itens BAIXO, de texto e layout, e nenhum bloqueia o uso.

## Não testado
- Navegação por Tab e anel de foco: o MCP não permite verificar.
- CA do sistema, `SSL_CERT_FILE`, wss com TLS, impressora ZPL, RTSP real e rede externa: ficaram fora do escopo desta rodada curta.
- As 17 ferramentas não HTTP não foram refeitas, só o JSON ↔ YAML e a Senha. A r15 já tinha passado todas.

## Sugestões de UX
- Mostrar a resposta descartada como informação, com um botão "Enviar de novo", em vez do estado de erro.
- Pôr o Binário em linha própria quando a largura for menor que cerca de 900 px.
- Nomear o passo interrompido no relatório do Parar.
