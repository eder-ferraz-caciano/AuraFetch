# QA desktop: cliente HTTP, rodada 13 (2026-12-18)

Teste às cegas pelo MCP `ui_*` (127.0.0.1:7360). O app (PID 948702, release) já estava rodando e não foi reiniciado. Servidores locais só em 127.0.0.1: HTTP/WS em 47320, TLS autoassinado em 47321, TLS com CA própria em 47322 e um "buraco negro" TCP em 47323. Todos foram encerrados no fim.
Scripts e evidências estão em `/tmp/claude-1000/s/589858393844/scratchpad/r13/`, e o log das chamadas em `scratchpad/r13-steps.log`.

## Veredito
**Aprovado com ressalvas.** Os dois ALTO e os cinco MÉDIO da r12 estão corrigidos. Não houve panic nem travamento, e o RSS ficou estável. Sobram um MÉDIO novo (o WebSocket cai ao trocar de item) e alguns BAIXO. Não há como confiar numa CA própria, o que fica anotado como limitação.

## Regressão (r12 + parcial da r11)
| # | Achado | r13 | Observação |
|---|---|---|---|
| r11-4 | O motivo de "Não enviado" só aparecia no Console | **Corrigido** | Aparece na área da resposta ("Não deu certo / Não enviado: A URL … não começa com http://"), num toast vermelho e numa linha abaixo da URL (veja `r13/naoenviado.png`) |
| A1 | Panic do rustls em `wss://`, preso em "Conectando…" | **Corrigido** | Todos os casos terminam em menos de 0,5 s com "✖ Não conectou", e o botão volta para Conectar. O log tem 0 panics |
| A2 | Janela fora da tela no X11 | **Corrigido (com ressalva)** | A origem real, pelo XTranslateCoordinates, é **0,37**, numa tela de 3440×1440, e `import -window` captura a janela inteira (1200×763). Porém o `WM_NORMAL_HINTS` ainda diz `user specified location: -599, -399`, e a janela fica no canto, não centralizada. O log registra "janela reaberta pelo X11: Canto" |
| M1 | O seletor de ambiente sumia | **Corrigido** | `cmbAmbiente` tem 296×36 em 1200 e 177×36 em 760. `edtQaCaminho` foi para o rodapé |
| M2 | Importar e Exportar só davam retorno no Console | **Corrigido** | `lblColecaoAviso` mostra "⚠ 1 workspace importado…", "✖ Não importou: …" e "✔ Exportado em …" |
| M3 | Postman: auth digest virava Herdar | **Corrigido** | Fica como Nenhuma, com o aviso "Auth digest não suportada…". O envio sai sem Authorization. Hawk no JSON do AuraFetch também vira Nenhuma com aviso |
| M4 | Postman: variáveis de pasta e scripts descartados | **Corrigido** | `{{rota}}` resolve para /echo. Os testes descartados aparecem no Console. O prerequest avisa que "roda pelo botão Rodar script, não a cada envio" |
| M5 | cURL em 760×640 tirava a resposta da tela | **Corrigido** | Com o painel aberto, `tabResposta` tem 150 px (veja `r13/curl760.png`) |
| B1 | Raw sem linguagem virava JSON | **Corrigido** | Sai como `text/plain; charset=utf-8` |
| B2 | Método FOO | **Corrigido** | Vira GET, com o aviso "Método FOO não suportado…" |
| B3 | JSON com BOM | **Corrigido** | `bom.json` foi importado |
| B4 | Mensagens de arquivo em inglês | **Corrigido (parcial)** | Agora diz "o arquivo não existe" e "é uma pasta, não um arquivo". Exportar para uma pasta que não existe ainda diz "o arquivo não existe". Veja BAIXO |
| B5 | Export sobrescrevia sem perguntar e gravava 0644 | **Corrigido** | Pergunta "Já existe exp1.json. Substituir…?". "Cancelar" mantém o arquivo e "Substituir" grava. O arquivo sai com 0600 |
| B6 | O export não dizia qual workspace | **Não corrigido** | A mensagem continua só com o caminho. O arquivo tem só o workspace atual |
| B7 | Nome duplicado | **Corrigido** | Reimportar cria "Coleção Postman ção 😀 (2)" |
| B8 | Campo QA vazio ou relativo | Não retestado | Segui a regra de usar só caminhos absolutos |
| r12-16 | Excluir ambiente com confirmação | Não testado | |

## wss / TLS
| Caso | Resultado |
|---|---|
| `ws://127.0.0.1:47320` | ✔ Conectado e ecoa (inclusive "olá 🚀") |
| `wss://` autoassinado (127.0.0.1 e localhost) | "O certificado do servidor não é confiável (autoassinado ou emitido por uma autoridade desconhecida)…". Mensagem clara |
| `wss://localhost:47322` com CA própria e SAN correto | Mesma mensagem de "não confiável". **Limitação:** não há na interface nenhuma opção para confiar numa CA (procurei cert, CA, TLS, SSL e configuração na árvore). Não testei `SSL_CERT_FILE` porque exigiria reiniciar o app. Pela nota, só as raízes webpki são aceitas, sem o repositório do sistema |
| `wss://` numa porta sem TLS | "Falha no handshake: received corrupt message of type InvalidContentType." (inglês, veja BAIXO) |
| `wss://127.0.0.1:1` | "conexão recusada (nada escutando nessa porta)" |
| `ws://` numa porta TLS | "Falha no handshake: a conexão caiu." |
| HTTPS autoassinado / CA própria | A mesma mensagem clara. No script, `fetch` dá "✖ Erro de rede: O certificado…" |

## Desconectar em cada estado
- Ocioso: o botão mostra "Conectar", então não há Desconectar a testar.
- Conectando (`ws://` e `wss://` num servidor que aceita e não responde): Desconectar dá "Desconectado / Conectar" em menos de 1 s, e o estado não volta depois de 3 s.
- Conectado: "Desconectado", e o servidor recebe o frame de close.
- Depois de um erro: o botão já volta para Conectar.
- O servidor fechou: "WebSocket: O servidor fechou a conexão." e Conectar.
- Enviar uma mensagem desconectado: só registra "WebSocket: Desconectado." e não trava.
- 4 cliques rápidos: termina em um estado coerente (Conectado/Desconectar).
- Trocar de método para GET: desconecta, como esperado.

## Panics, janela e memória
- **Panics:** 0 no `aurafetch-qa13.log`, do começo ao fim. O log tem 4 linhas, todas da inicialização (o Wayland não abriu a janela em 5 s e o app reabriu pelo X11).
- **Janela:** 0x600004, origem 0,37, 1200×800 (área do cliente 1200×763), visível. Os hints de posição estão defasados (−599,−399).
- **RSS:** 80 212 KB no início (40 s de uptime) e 102 804 KB no fim (6 min 41 s), depois de carregar /big (5,7 MB) e importar 4 vezes. Está estável.

## Smoke
- HTTP: GET com acento e emoji na query, /big com 5,7 MB em 79 ms, redirect seguido, 401 e 500 marcados com ✖, PNG, binário ("use Salvar…"), HTML sem execução, /slow com Cancelar dando "Cancelado." em menos de 0,5 s, HEAD e OPTIONS. Todos OK.
- Postman: GET com query e Basic da pasta, Texto, XML, GraphQL (`{"query","variables"}`), urlencoded e multipart. Todos OK.
- Scripts: `console.log` com emoji, `pm.environment.set`, `fetch` local, erro de sintaxe, `throw`, laço infinito parado em 10 s ("laço infinito?") e script vazio ("Escreva o script primeiro."). O app continuou respondendo.
- Importar e exportar: veja a regressão. A pasta e os arquivos inexistentes, inválidos, vazios ou de outro formato dão mensagens claras.

## MÉDIO

### [MÉDIO] Trocar de item derruba a conexão WebSocket
- Onde: WebSocket, árvore da coleção.
- Passos: 1. Conectar "WSS" a `ws://127.0.0.1:47320/ws`. 2. Clicar em outra requisição. 3. Voltar para "WSS".
- Esperado: a conexão continua aberta, ou pelo menos um aviso antes de fechar. A r12 prometia "trocar de item não perde o envio".
- Obtido: o servidor recebe o close (op 8) na hora. Ao voltar, aparecem "Desconectado / Conectar", e as mensagens anteriores somem do painel. Além disso, a requisição GET de destino mostra o status "Desconectado", que é do WS.
- Evidência: as saídas de `r13/w3.py` e `r13/w5.py`, mais o `r13/srv.log`.

## BAIXO
- **A resposta HTTP some ao trocar de item:** enviar "GET com query" (200), clicar em "XML raw" e voltar deixa o status "Resposta" com "Sem resposta ainda". A nota da r12 diz que a resposta se mantém. (Pode ser que só valha para um envio em andamento.)
- **"&" some na linha de erro abaixo da URL:** com Params a=1 e b=dois, a linha mostra `sem-esquema/x?a=1b=dois`. O toast e a área da resposta mostram `?a=1&b=dois` corretamente. Provavelmente o `&` é tratado como mnemônico do Label (`r13/naoenviado.png`).
- **Uma pasta inexistente no export diz "o arquivo não existe":** `/…/naoexiste/x.json` e `/proc/x.json` dão a mesma mensagem. O melhor seria "a pasta … não existe" ou "sem permissão para gravar".
- **Cancelar a substituição mantém "✔ Exportado em …"** do export anterior. Parece que exportou de novo.
- **Mensagem do TLS em inglês:** "received corrupt message of type InvalidContentType" ao usar `wss://` numa porta sem TLS. O melhor seria "o servidor não respondeu TLS (é ws://?)".
- **Erro de sintaxe do script:** "símbolo inesperado ';', primary expression na linha 1, coluna 22 (native)" para `let = ;`. A coluna conta um prefixo interno, e a frase mistura português e inglês.
- **Janela no canto:** não está centralizada, e os hints de posição continuam −599,−399.
- **O export não diz qual workspace** foi exportado (igual à r12).

## Não testado
- wss com uma CA confiável de verdade: o app não tem como confiar numa CA local, e um site público exigiria rede externa.
- `SSL_CERT_FILE` e o repositório do sistema, porque exigiria reiniciar o app.
- Excluir ambiente. Campo QA vazio ou relativo. Teclado (Tab) e tema escuro nesta rodada.

## Sugestões de UX
- Adicionar uma opção por workspace para confiar num certificado de CA (PEM) ou num "certificado deste host", pensando em ambientes de dev.
- Manter as conexões WS por item em segundo plano e mostrar um indicador na árvore.
- Dizer na mensagem de export qual workspace foi exportado e quantos itens ele tem.
