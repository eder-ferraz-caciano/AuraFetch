# QA: cliente HTTP do desktop (rodada 12), 2026-12-18

Testei às cegas pelo MCP de QA (`ui_*`), no app já aberto (PID 893614, que caiu para X11 sozinho). Os servidores de teste ficaram em 127.0.0.1: 47320 (eco, lenta de 40 s, binário, PNG, WS) e 47321 (o mesmo servidor com TLS e certificado autoassinado). Não houve tráfego para fora da máquina.

- **RSS:** 78,9 MB no início, 118 MB depois de importar 2000 itens e 119,5 MB no fim (estável).
- **Panics:** 0 no início e **7 no fim**. Todos são do rustls, e cada um corresponde a uma tentativa de `wss://`. Veja o primeiro achado.
- **Evidências:** scripts e saídas em `/tmp/claude-1000/s/589858393844/scratchpad/r12/`, passos do MCP em `/tmp/claude-1000/s/589858393844/scratchpad/r12-steps.log` e log do app em `/tmp/claude-1000/s/589858393844/scratchpad/aurafetch-qa12.log`. O screenshot pelo X11 é `r12/claro.png`; ele só captura a parte da janela que está dentro da tela.

## Regressão dos achados da r11

| # | Achado r11 | r12 | Observação |
|---|---|---|---|
| 1 | Wayland sem resposta | **Corrigido** | O log mostra "backend gráfico: wayland", depois "não abriu a janela em 5 s; reabrindo pelo X11" e "backend gráfico: x11". Veja o achado novo sobre a posição da janela. |
| 2 | Excluir não apaga | **Corrigido** | A confirmação aparece dentro do app (`pnlConfirma`). "Cancelar" mantém o item e "Excluir" apaga. A tecla Delete abre a confirmação e Esc fecha. O texto conta os filhos, por exemplo "(99 requisições)". |
| 3 | Vários cliques em Enviar / não dá para cancelar | **Corrigido** | Enviar vira "Cancelar" e o status muda para "Cancelado." em menos de 0,3 s. Enter na URL não cancela nem duplica. A resposta lenta que chega depois é descartada: não vai para o status, o histórico nem o Console. |
| 4 | Status velho em erro antes do envio | **Corrigido (parcial)** | O status vira "✖ Não enviado" para URL sem esquema, URL vazia, só espaços, variáveis GraphQL quebradas, Binário sem arquivo e header com acento. O motivo, porém, só aparece no Console. A aba Corpo mostra "Sem resposta ainda". |
| 5 | Header com acento / mensagem em inglês | **Corrigido** | A mensagem diz em português qual header e qual caractere ("ç") causaram o erro. |
| 6 | URL estreita em 760×640 | **Corrigido** | `edtUrl` tem 253 px e `lblStatus` tem 225 px. |
| 7 | Content-Type no GET | **Corrigido** | Uma requisição nova só traz `Accept`. Corpo vazio ou GET não manda Content-Type. |
| 8 | `user:pw@` ignorado | **Corrigido** | Vira Basic, inclusive com `%C3%A9` e `%40` decodificados. |
| 9 | URL vazia com espaço duplo | **Corrigido** | Agora diz "A URL está vazia: digite o endereço…". |
| 10 | cURL com `ftp://` | **Corrigido** | É recusado com uma mensagem clara no painel, e nenhuma requisição é criada. |
| 11 | "Erro de tipo" nos erros de rede do script | **Corrigido** | Agora diz "✖ Erro de rede: Sem conexão: conexão recusada". |
| 12 | `setEnv` sem ambiente | **Corrigido** | Aparece o aviso "⚠ Nenhum ambiente ativo: 'k1' vai para as Globais…". |
| 13 | Precedência pasta × ambiente | **Corrigido** | O ambiente vence (/env). Sem ambiente, vale a pasta (/pasta). |
| 14 | Limpar histórico sem confirmação | **Corrigido** | Pergunta "Apagar 10 envios do histórico deste workspace?", e "Cancelar" mantém as entradas. |
| 15 | Corpos Texto e XML ausentes | **Corrigido** | Texto vai como `text/plain; charset=utf-8` e XML como `application/xml`. Um Content-Type manual vence. |
| 16 | Excluir ambiente com confirmação | Não testado diretamente | O mecanismo de confirmação é o mesmo dos itens 2 e 14. |

## ALTO

### [ALTO] Todo `wss://` derruba a thread com um panic do rustls e fica em "Conectando…" para sempre
- Onde: WebSocket (método WS), e também GET com uma URL `wss://`, que muda para WS sozinho.
- Passos: 1. Escolher o método WS. 2. Usar a URL `wss://127.0.0.1:47321/ws` (servidor TLS autoassinado) ou `wss://127.0.0.1:47320/ws` (porta sem TLS). 3. Clicar em Conectar.
- Esperado: um erro claro, como "certificado não confiável" ou "o servidor não fala TLS".
- Obtido: depois de mais de 60 s o status continua "Conectando…" e o botão continua "Desconectar". Clicar em "Desconectar" não faz nada. Só sai desse estado trocando o método para GET e de volta para WS. O log registra um panic por tentativa (7 no total): "Could not automatically determine the process-level CryptoProvider from Rustls crate features" (`rustls-0.23.49/src/crypto/mod.rs:251`). `wss://127.0.0.1:1` dá "conexão recusada" só porque falha antes de chegar ao TLS. Por isso, **nenhum** `wss://` funciona, nem com um certificado válido. O app em si continuou respondendo.
- Evidência: `/tmp/claude-1000/s/589858393844/scratchpad/aurafetch-qa12.log` (linhas 5, 18, 30, 42, 54, 66 e 78) e as saídas de `r12/ws.py` e `r12/ws2.py`.
- Provável causa: `desktop/rust/Cargo.toml:49`. O tungstenite usa `rustls-tls-webpki-roots` sem um provedor definido, e o `ureq` 2 também traz o rustls. Assim, o `ClientConfig::builder()` dentro de `tungstenite::client_tls_with_config` (`desktop/rust/src/modulos/http/websocket.rs:116`) não sabe que provedor usar e entra em panic. A correção é chamar `CryptoProvider::install_default()` no início do app ou ativar só uma feature de provedor. A thread que entrou em panic também precisa devolver o erro para a interface.

### [ALTO] Na queda para o X11, a janela abre quase toda fora da tela
- Onde: na inicialização, quando o app cai do Wayland para o X11.
- Obtido: `xprop` na janela 0x600004 mostra `WM_NORMAL_HINTS: user specified location: -599, -399` com o tamanho 1200×800. O `import -window` só conseguiu capturar 601×401 px, o canto inferior direito (veja `r12/claro.png`). Para o usuário, a janela aparece cortada no canto superior esquerdo.
- Esperado: a janela centralizada e dentro da tela.
- Ressalva: só observei isso nesta abertura. A posição parece um centro calculado com uma tela de tamanho 0, (0−1200)/2 ≈ −600.
- Evidência: `r12/claro.png` e a saída de `xprop`.

## MÉDIO

### [MÉDIO] O seletor de ambiente some no modo QA
- Onde: na coleção, em `pnlAmbiente`.
- Obtido: em 1200×763 e em 760×640, `cmbAmbiente` fica com altura 0. O campo `edtQaCaminho` ocupa os 36 px do painel. Pelo MCP ainda dá para escolher o ambiente, mas na tela ele não aparece. Na r11, `cmbAmbiente` tinha altura normal.
- Esperado: o campo de QA embaixo ou ao lado, sem esconder o ambiente.

### [MÉDIO] Importar, Exportar e erros antes do envio só dão retorno no Console
- Passos: importar um JSON inválido, vazio, inexistente ou de outro formato, ou exportar com sucesso.
- Obtido: as mensagens ("1 workspace importado…", "✖ Importar: O arquivo não é um JSON válido (linha 1, coluna 16)", "Exportado em …") só aparecem na aba Console da resposta. O status não muda e nenhum toast aparece. Com a aba Corpo aberta, o usuário não sabe se deu certo. O mesmo vale para o motivo de "✖ Não enviado".
- Esperado: um toast ou uma mensagem no status.

### [MÉDIO] Importar Postman: uma auth não suportada vira "Herdar" sem aviso e manda o token de outro lugar
- Passos: importar uma requisição com `auth.type = "digest"` numa coleção com auth Bearer.
- Obtido: a auth fica em "Herdar da pasta", e a requisição sai com `Authorization: Bearer tok-colecao`, uma credencial que o usuário não escolheu. Nada aparece no Console. O mesmo acontece no workspace JSON com `auth.type = "hawk"`.
- Esperado: cair em "Nenhuma" e avisar ("Auth digest não suportada em …").

### [MÉDIO] Importar Postman: as variáveis de pasta e os scripts de teste são descartados sem aviso
- Obtido: `variable` em "Pasta A" (`rota=echo`) não foi importada, e `{{rota}}` saiu literal (`/%7B%7Brota%7D%7D`). Os eventos `listen: "test"` da coleção e das requisições sumiram. Só o `prerequest` da coleção virou script da pasta raiz, e ele não roda ao enviar: "pre colecao" nunca apareceu no Console. A mensagem de importação não cita nada disso.
- Esperado: importar o que é suportado e listar no Console o que ficou de fora.

### [MÉDIO] Com o painel de cURL aberto, a resposta some em 760×640
- Passos: em 760×640, clicar em "Colar cURL" e deixar o painel aberto.
- Obtido: `pnlCurl` ocupa 176 px e `tabRequisicao` 202 px fixos. Sobra 46 px para `pnlResposta`, e `tabResposta` fica com altura 0, então o corpo e o Console ficam invisíveis. Ao fechar o painel de cURL a resposta volta a ter 230 px.

## BAIXO
- **Raw sem linguagem vira JSON:** no Postman, `body.mode = raw` sem `options.raw.language` vira o tipo JSON e é enviado com `application/json`. O padrão do Postman é texto.
- **Método desconhecido:** um workspace com `"method": "FOO"` é importado, a árvore mostra "FOO" e o envio usa FOO (501), mas o combo de método mostra GET (índice 0).
- **JSON com BOM é recusado:** a mensagem é "não é um JSON válido (linha 1, coluna 1)". Editores no Windows salvam com BOM.
- **Mensagens de arquivo em inglês ou estranhas:** "✖ Importar: No such file or directory", "✖ Exportar: Is a directory", "Não li o arquivo existe.bin: No such file or directory" e "Não li o arquivo : Is a directory" (sem nome). Uma pasta passada para Importar diz "não é texto UTF-8".
- **Exportar sobrescreve sem perguntar** e grava o arquivo com permissão 0644, com tokens e senhas em texto claro. O `workspace.json` interno é 0600.
- **Exporta só o workspace atual:** a mensagem "Exportado em …" não diz qual workspace foi exportado.
- **Workspaces duplicados com o mesmo nome:** reimportar cria um segundo workspace com o mesmo nome. Os dois são independentes, o que é correto, mas não há como distingui-los.
- **Campo QA:** com o campo vazio, exporta para o último caminho usado. Um caminho relativo grava na pasta de trabalho do app (`desktop/`). Apaguei o `relativo.json` que criei lá.
- **Requisição em andamento perdida ao trocar de item:** ao selecionar outra requisição enquanto a lenta está em andamento, a primeira some sem aviso. Ao voltar, ela mostra "Enviar" e "Resposta" vazios, e a resposta não aparece nem no histórico. O mesmo vale para uma resposta já recebida, que se perde ao voltar para o item.
- **HTTPS autoassinado:** dá "✖ Sem conexão: não conectou", sem citar o certificado.
- **Script mostra o valor salvo:** a saída do script exibe o valor de variáveis ("salva (v1…)"). Para tokens, seria melhor mascarar.

## O que passou (novos nesta rodada)
- **Importar Postman v2.1** (pastas aninhadas, `variable` da coleção virando o ambiente "(variáveis)", auth Bearer, Basic, API Key na query, OAuth2 e noauth, header desativado, raw JSON e XML, urlencoded com item desativado, formdata com arquivo, GraphQL com variáveis, `file`): todas as 11 requisições foram enviadas como esperado.
- **Workspace JSON** (formato do AuraFetch/React): ambiente ativo, auth Bearer, variáveis da pasta, query com acento, header desativado e requisição sem campos opcionais funcionaram. JSON inválido, vazio, `{"foo":1}`, lista e Latin-1 dão mensagens claras.
- **Ida e volta:** depois de exportar, reimportar e exportar de novo, os dois arquivos ficaram idênticos (ignorando ids). As cópias recebem ids novos e são independentes.
- **Corpo Binário:** 10 B e 5 MB enviados com `application/octet-stream`. Arquivo inexistente, sem permissão ou pasta dão "✖ Não enviado" e nada chega ao servidor.
- **Tema claro:** alterna e o botão vira "Tema escuro". O app segue funcionando, e o trecho capturado está legível.
- **Árvore com 2047 itens:** importa em cerca de 1 s. Selecionar o último item leva 0,3 s, digitar não trava, e excluir uma pasta de 99 itens ou duplicar uma pasta de 100 funciona.
- **Cancelar:** libera a tela na hora. O servidor recebe a requisição, como já se sabia, e isso não causou outro problema.

## Não testado
- **Salvar resposta:** usa o diálogo nativo, e o campo QA não vale para ele. Não foi gravado nenhum arquivo.
- **Escolher o arquivo binário pela interface:** `edtArquivo` é só leitura. Testei por importação.
- **`wss://` com certificado válido:** não houve servidor externo. Pela causa do panic, deve falhar também.
- **Contraste do tema claro na janela inteira:** a captura pelo X11 só pegou a parte visível.
- **Foco por Tab e Excluir ambiente.**

## Sugestões de UX
- Mostrar um toast para Importar, Exportar e erros antes do envio.
- Manter uma resposta por requisição e avisar quando um envio em andamento for abandonado.
- Na importação, gerar um relatório do que ficou de fora (auth, variáveis de pasta, testes).
- Recolher o painel de cURL automaticamente depois de "Criar".

## Veredito
14 dos 15 achados da r11 foram corrigidos e 1 foi corrigido em parte, além do Wayland. Importar, Exportar, corpos e a árvore grande estão sólidos. **Não aprovado** por dois achados ALTOS novos: o panic do rustls quebra todo `wss://`, e a janela abre fora da tela na queda para o X11. O seletor de ambiente escondido no modo QA também precisa de ajuste.
