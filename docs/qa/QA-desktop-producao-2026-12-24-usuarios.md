# QA desktop — prontidão para produção, rodada 17 (2026-12-24), 4 chapéus

- App: binário release, instância de QA com PID 223982, backend Wayland nativo. Os dados do HTTP ficaram em `qa-aura-r17-dados`.
- Dirigido pelo MCP de QA em 127.0.0.1:7360, pelas ferramentas `ui_*`.
- HTTP testado contra um servidor local (`srv.py` em 127.0.0.1:47380), já encerrado.
- Câmera real: `rtsp://192.168.1.51:554/onvif1`, sem senha.
- Scripts em `/tmp/claude-1000/s/589858393844/scratchpad/r17/`.
- **Limitação importante:** não houve captura de tela.
  - O app roda em Wayland nativo, sem cliente X11, então o `import -window` não serve.
  - O D-Bus do GNOME Shell respondeu "Screenshot is not allowed".
  - Por isso o layout foi avaliado pelos retângulos do `ui_tree`.
  - O vídeo foi avaliado por `vidCamera.position()` e `playing()`, sem comparar pixels. Nenhum screenshot da câmera foi gravado.

## Achados

### [ALTO] Ao vivo congela depois de Parar → Ver ao vivo rápido, e a tela continua dizendo "✔ Ao vivo"
- **Onde:** RTSP > Ver ao vivo, câmera real Yoosee pelo caminho sem DESCRIBE.
- **Passos:**
  1. Abra Ver ao vivo e espere o vídeo andar.
  2. Clique em Parar e, menos de 0,5 s depois, em Ver ao vivo.
  3. Repita algumas vezes.
- **Esperado:** o vídeo volta em cerca de 5 s ou, se não voltar, aparece um erro ou uma nova tentativa.
- **Obtido:**
  - **Ciclos rápidos** (Parar, 0,3 s, Ver ao vivo), 5 tentativas: em 3, a posição não passou de 2 s em 10 s.
    - No fim, o player ficou preso para sempre: `position` = 0,405 s e `playing` = false por mais de 60 s.
    - Mesmo assim, o diagnóstico dizia "✔ Ao vivo: rtsp://192.168.1.51:554/onvif1" e o botão mostrava "Parar".
    - O log registrou "primeiro quadro da câmera repassado ao player" em todos os ciclos, ou seja, a ponte entrega o primeiro quadro e o player para.
  - **Segunda sessão** (Parar, 0,2 s, Ver ao vivo), 3 repetições:
    - na 1ª, 20 s em "Abrindo o vídeo…" com a posição em 0,0 e sem prazo;
    - na 2ª e na 3ª, o vídeo voltou em cerca de 10 s e 5 s.
  - **Ciclos espaçados** (4 s entre Parar e Ver ao vivo), 5 de 5 ok: a posição anda a partir de cerca de 5 s.
- **Ligação com a rodada anterior:** é o mesmo sintoma "congelado no primeiro quadro" e continua acontecendo. O gatilho é reabrir enquanto a sessão anterior com a câmera ainda está fechando.
- **Impacto:** o usuário vê uma imagem parada e um "✔ Ao vivo" falso.
- **Correção sugerida:**
  - um watchdog: se `position` não avança em N s, mostrar erro ou reconectar;
  - ou esperar o TEARDOWN da sessão anterior antes de abrir a nova.
- **Evidência:** saída deste teste e o log do app (linhas `aurafetch[ponte]`).

### [MÉDIO] Lista de câmeras e tema gravados fora da pasta de dados, no mesmo arquivo da instância do dono
- **Onde:** RTSP > Salvar e preferência de tema.
- **Passos:**
  1. Rode o app com `AURAFETCH_DADOS=<pasta>`.
  2. Salve uma câmera.
- **Esperado:** tudo isolado em `<pasta>`.
- **Obtido:**
  - Só o `workspace.json` do HTTP vai para a pasta.
  - `rtsp.salvas` e `preferencias.tema` vão para `~/.config/aura_fetch/storage.json` (0644).
  - É o mesmo arquivo da instância do dono, que estava aberta.
  - A lista já abriu com uma câmera de teste de outra rodada (`rtsp://usuário@127.0.0.1:1/ação`).
  - Com duas instâncias, a última que grava vence, e pode apagar câmeras salvas pela outra.
- **Limpeza:** a câmera de teste que eu salvei foi removida. O tema gravado nesse arquivo ficou "claro", porque alternei o tema durante o teste.
- **Correção sugerida:** passar o `LocalStorage` para a pasta de `AURAFETCH_DADOS`, ou documentar a exceção.

### [MÉDIO] A memória não volta depois de usar a câmera
- **Medições de RSS:**
  - 86 MB no início;
  - cerca de 100 MB depois de Diagram e Ingest;
  - 413 MB depois de 5 ciclos rápidos de ao vivo;
  - 490 MB com a câmera parada;
  - estável entre 497 e 498 MB durante 3 min ao vivo;
  - 540 a 550 MB no fim, com a câmera parada.
- **CPU ao vivo:** cerca de 21 % de um núcleo, o que está ok.
- **Avaliação:** não cresce de forma contínua, mas cada abertura do player parece reter de 60 a 80 MB.

### [BAIXO] "Copiar resultado" do JSON ↔ YAML habilitado sem resultado
- **Passos:** abra o JSON ↔ YAML vazio e clique em Copiar resultado.
- **Obtido:** a tela diz "Copiado." e não há nada para copiar.
- **Por que importa:** o checklist da r8 diz "Copiar só com conteúdo".

### [BAIXO] O nome da variável na mensagem do HTTP inclui o resto da URL
- **Passos:** use a URL `{{naoexiste}}/x` e clique em Enviar.
- **Obtido:** "A variável {{naoexiste}}/x não tem valor".
- **Esperado:** "A variável {{naoexiste}} não tem valor".

### [BAIXO] O status do HTTP diz só "✖ Não enviado"
- **Obtido:** o motivo (URL vazia, header com acento, variável sem valor…) aparece só no painel de resposta e no Console.
- **Sugestão:** pôr o motivo curto no `lblStatus`.

### [BAIXO] Corpo JSON inválido é enviado sem aviso
- **Passos:** use o corpo `{"a": 1, }` com o tipo JSON e envie.
- **Obtido:** a requisição sai com Content-Type JSON, sem aviso no painel nem no Console. O editor JSON↔YAML do próprio app detecta esse erro.
- **Também:** a linha de header "linha sem dois pontos" é ignorada em silêncio.

### [BAIXO] Mensagens de erro do sistema em inglês no Diagram e no Ingest
- **Casos:**
  - um caminho com 5000 caracteres dá "…: File name too long (os error 36)";
  - um caminho com NUL dá "file name contained an unexpected NUL byte".

### [BAIXO] Textos do RTSP
- **Testar:** "sem pedir senha (A câmera pede usuário e senha (401).)", com parênteses aninhados e maiúscula no meio da frase.
- **Remover:** não dá nenhum retorno, nem pede confirmação. O diagnóstico continua com o texto da câmera anterior.
- **Diagnóstico velho:** depois de trocar o PTZ para Yoosee, ele continua com "✖ Informe a porta ONVIF".
- **PTZ Yoosee:** não dá nenhum retorno de envio. Não sei se a câmera moveu: não dá para ver a imagem.
- **Foto:** uma foto de 0,3 KB aparece como "0 KB".
- **Sem HTTP:** com a porta 80 fechada, a tela lista 9 linhas "conexão recusada". Bastaria "a porta 80 está fechada".

### [BAIXO] RTSP em 760×640 fica apertado
- **Câmeras salvas:** o combo das câmeras salvas fica com **96 px**, e a URL fica ilegível.
- **Vídeo:** a área do vídeo e da foto fica com 312×174 px, porque o painel lateral (Diagnóstico e PTZ) tem largura fixa de 320 px.

### [BAIXO] Outros detalhes
- **Etiquetas:** o 1º item da lista é "Config CI", que um usuário leigo não entende. Sugestão: "Codificação UTF-8 (^CI28)".
- **Etiquetas, conversão para DPL:** o aviso diz "13 elementos", mas a lista tinha 12.
- **Ingest:** "cerca de 1103628 tokens", sem separador de milhar. Durante a leitura, aparece "Lendo 633 arquivos…" e o resultado é de 336.
- **HTTP:** respostas locais mostram "0 ms". Sugestão: "<1 ms".
- **Rede:** "Testar porta" com a URL `http://127.0.0.1:47380/x` e a porta vazia não aproveita a porta da URL.
- **Runner:** com "espera status 200", sem o `=`, o erro diz "use =, !=, contém, < ou existe". O placeholder do editor mostra "espera status" sem operador.
- **JWT:** as datas aparecem em UTC. No Cron, os horários são locais.
- **HTTP:** "Duplicar" põe a cópia no fim da pasta, e não logo abaixo do original.

## Fluxo completo por tela

| Tela | Fluxo | Resultado |
|---|---|---|
| Diagram | analisar pasta, nós e cabos certos (src→util, web→src), pasta com acento e emoji, detalhes, Visão geral, repositório real com 339 arquivos em 0,5 s | ok |
| Diagram | caminho vazio, espaços, inexistente, arquivo, /root, 5000 caracteres, NUL | ok, mas 2 mensagens em inglês |
| Ingest | gerar, ignorar .env e binário, RESUMO.md, copiar (conferido com wl-paste), pasta vazia, inexistente, arquivo, repositório grande com troca de tela no meio | ok |
| Ingest | Salvar .txt / RESUMO.md (diálogo nativo) | não testado |
| RTSP | Ver ao vivo, 3 min estável, troca de aba durante o ao vivo, Testar (veredito certo), zoom digital (de 1 a 4× e enquadramento), Foto num servidor local, MJPEG e Foto sem HTTP (erro claro) | ok |
| RTSP | ciclos rápidos de Parar → Ver ao vivo | **falha (ALTO)** |
| RTSP | Descobrir ONVIF (nenhuma porta respondeu, mensagem clara), PTZ Yoosee (comando sem retorno) | parcial: não consegui confirmar o movimento |
| RTSP | Salvar e Remover câmera, URL inválida, sem host, com espaço, gigante, porta fechada, host sem rota (5 s) | ok, mas a persistência fica fora da pasta de dados (MÉDIO) |
| Rede | ping local e LAN, porta aberta, fechada, 0, 99999, "abc", host inválido e gigante, DNS de localhost | ok |
| Rede | Meu IP público, DNS externo | não testado (rede externa) |
| Texto e dados | Base64, Base64 URL, URL, Hex, ida e volta conferidas com Python; erros de decodificação; 1 MB com emoji, bidi e NUL em 1 s | ok |
| Texto e dados | Hash MD5, SHA-1, SHA-256 e SHA-512, com e sem salt, com acento, conferidos com hashlib | ok |
| Texto e dados | JSON ↔ YAML (números grandes, "yes", "0123", chave duplicada, erros com linha e coluna, 100 mil `[`), Diff (com e sem espaços), Regex (grupos, nomeados, troca, flags, padrão inválido, backtracking em 5000 caracteres) | ok, mas Copiar fica habilitado vazio |
| Geradores | UUID v4, v7 (ordenado) e v1 conferidos com a biblioteca `uuid`, limites de quantidade (de 1 a 1000), maiúsculas e sem hífens | ok |
| Geradores | Senha (todos os grupos em 50 senhas, sem ambíguos, tamanho de 4 a 256, nenhum grupo marcado) | ok |
| Geradores | Códigos: EAN-13, EAN-8 e UPC-A com dígito conferido à mão; Code 39, Code 128 e ITF com erros claros; QR com 5000 caracteres; lote misto | ok |
| Geradores | Salvar SVG e lote (diálogo nativo) | não testado |
| Validação | CPF/CNPJ: 10 gerados e todos válidos pelo meu algoritmo; válidos, inválidos, repetidos e CNPJ alfanumérico | ok |
| Validação | JWT: ler, conferir HS256, segredo errado, vencido, assinar HS512 conferido com hmac, entradas ruins | ok |
| Validação | Cron: 11 expressões, incluindo 29/2, 31/4, fora da faixa e @daily | ok |
| Etiquetas | modelo, editar elemento (escape `^FH` de `^` e `~`), mover, ZPL→DPL→ZPL, imprimir num socket local (369 bytes conferidos), porta fechada, sem rota, host inválido | ok |
| Etiquetas | Prévia exata (Labelary online) | não testado (rede externa) |
| HTTP | criar pasta e requisições, POST JSON com variáveis, headers, Bearer, Basic (`dTpw` conferido), API Key, cURL ↔ requisição, snippet, duplicar, excluir com confirmação | ok |
| HTTP | Runner com `repetir 2`, `intervalo`, extract `-> ambiente` e `espera` status, json e tempo: 4 de 4 passos e 10 de 10 asserções | ok |
| HTTP | lento: Cancelar em 0,5 s, prazo de 30 s com mensagem, Parar do Runner num passo lento ("■ Parado em Lento"), troca de tela e de requisição no meio, 3 cliques rápidos | ok |
| HTTP | URL vazia, sem esquema, ftp, com espaço, porta 99999, porta fechada, sem rota, 500 HTML, JSON quebrado, redirect, URL de 20 KB, header com acento | ok (mensagens só no painel) |
| HTTP | exportar (0600), importar o export ("Meu workspace (2)"), arquivo inexistente, arquivo que não é JSON; persistência gravada no `workspace.json` | ok |
| Janela | 1200×765, 760×640 e 1920×1080, nas 9 telas: nenhum controle estreito, fora da janela ou sobreposto pelo `ui_tree` | ok, mas o RTSP fica apertado em 760 |
| Janela | tema claro ↔ escuro pelo botão e por Ctrl+Shift+L, com o rótulo certo | ok |
| Geral | fechar e reabrir o app | **não testado** (pediram para não encerrar o PID) |

## Robustez
- **Panics:** 0. O log tem só "backend gráfico: wayland" e as linhas da ponte RTSP.
- **Travamento:** nenhum em cerca de 30 min. O MCP respondeu o tempo todo.
- **Memória:** RSS de 86 MB no início e de 550 MB no fim (veja o MÉDIO).

## Não testado
- **Screenshots de tudo**, inclusive a comparação de quadros da câmera: a captura no Wayland foi negada. Por isso "a imagem se move" foi inferido só pela posição do player, que avança. Nos casos congelados, a posição também parou.
- **Movimento físico do PTZ.**
- **Diálogos nativos:** Escolher pasta, Salvar .txt, Salvar SVG e Salvar foto.
- **Fechar e reabrir o app**, e a persistência entre execuções. Só confirmei que os arquivos foram gravados.
- **Foco por Tab e contraste real das cores.**
- **Rede externa:** Labelary, Meu IP público, DNS público, HTTPS e WebSocket.
- **Som da câmera.**

## Sugestões de UX
- Detectar um vídeo parado (a posição não avança) e mostrar "a câmera parou de enviar imagens — reconectando…".
- Na câmera sem HTTP, oferecer "Foto do quadro atual" a partir do ao vivo.
- Pôr o motivo resumido de "Não enviado" no status do HTTP, e avisar quando o corpo JSON é inválido antes de enviar.
- No RTSP abaixo de cerca de 900 px, levar o painel de Diagnóstico e PTZ para baixo do vídeo.

## Veredito
**Pronto para produção: não, ainda.** O app está sólido: 0 panic, cálculos conferidos à mão e HTTP e Runner completos. Falta resolver dois pontos:
- **ALTO:** o ao vivo do RTSP congela depois de Parar → Ver ao vivo rápido e mostra "✔ Ao vivo" falso. É justamente o sintoma da rodada anterior.
- **MÉDIO:** câmeras e tema ficam fora de `AURAFETCH_DADOS`, num arquivo dividido com a instância do dono.

Com essas duas correções e um reteste do ciclo da câmera, o veredito passa a "sim".
