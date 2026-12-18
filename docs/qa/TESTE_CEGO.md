# Teste cego — AuraFetch (modo HTTP Client)

Data: 2026-12-18 · Alvo: http://localhost:5173/AuraFetch/ (Vite dev, navegador embutido, Chromium) · Modo Dev Tools ignorado.
Observação: durante o teste o overlay de erro do Vite (edições em `src/modulos/devtools/*`) apareceu várias vezes e roubou o foco do teclado; foi escondido via JS só para continuar. Não é bug do HTTP Client.

## Bugs

### [CRÍTICO] Importar arquivo no formato AuraFetch substitui TODAS as coleções sem confirmação
- Onde: barra lateral > ícone Importar
- Passos: 1. Ter vários workspaces. 2. Importar um `.json` válido no formato AuraFetch (ex.: `[{"id":"ws_x","type":"workspace","name":"Substituto","children":[]}]`).
- Esperado: perguntar "substituir tudo ou mesclar?" (ou adicionar como workspace novo, como faz com Postman).
- Obtido: todos os workspaces, histórico e ambientes somem na hora; nenhum diálogo, nenhum desfazer. Só resta "Substituto".
- Provável causa: `src/modulos/http/colecao/useColecao.ts:251` (`setColecao(nos)`) — o comentário na linha 231 diz "substitui tudo".
- (Os dados de teste foram restaurados depois para um Workspace Padrão equivalente ao inicial.)

### [ALTO] `pm.response.json()` / `aurafetch.response.json()` devolvem Promise, não o objeto
- Onde: aba Testes da requisição
- Passos: 1. GET https://httpbin.org/anything?a=1. 2. Testes: `pm.test('json', () => pm.expect(pm.response.json().args.a).to.eql('1'));` 3. Enviar.
- Esperado: passa (no Postman `json()` é síncrono; scripts importados do Postman dependem disso).
- Obtido: falha com "Cannot read properties of undefined (reading 'a')"; `aurafetch.log(JSON.stringify(pm.response.json()))` imprime `{}`. Mesma coisa com `aurafetch.response.json()`. `aurafetch.response.body` (string) funciona.
- Provável causa: `src/modulos/http/script/script.api.ts:160-161` (`text: async`, `json: async`).

### [ALTO] Painel de resposta fica fora da tela em janelas até ~1100 px
- Onde: tela da requisição
- Passos: 1. Janela 1024x768. 2. Abrir uma requisição e enviar.
- Esperado: requisição e resposta divididas na largura disponível.
- Obtido: o painel da requisição tem 800 px fixos; a resposta começa em x≈1083 e fica invisível em 1024 px (largura 0). Em 1280 px sobram ~197 px (aba Console cortada); em 1440 px ~357 px e a aba Console ainda sai da borda.
- Provável causa: `src/modulos/http/requisicao/RequisicaoTela.tsx:56` (`useState(800)`, sem limite pela largura da janela).

### [MÉDIO] Body x-www-form-urlencoded é enviado com `Content-Type: application/json`
- Passos: 1. Nova Requisição (vem com header Content-Type: application/json). 2. POST https://httpbin.org/post, Body > x-www-form-urlencoded, par `a&b=c` = `São Paulo + 100%`. 3. Enviar.
- Esperado: Content-Type `application/x-www-form-urlencoded` (o servidor preenche `form`).
- Obtido: corpo codificado certo, mas `Content-Type: application/json`; httpbin devolve `form: {}`. No FORM-DATA o header é trocado corretamente (multipart com boundary) — comportamento inconsistente.
- Provável causa: `montarRequisicao.ts:142` só preenche o tipo quando falta; o header padrão de `fabricas.ts:13` sempre existe.

### [MÉDIO] Importação Postman: corpo "raw" de texto vira JSON
- Passos: importar coleção v2.1 com `body.mode=raw`, `raw:"texto puro"` sem `options.language`.
- Obtido: requisição fica com tipo JSON e o snippet/envio usam `Content-Type: application/json`. Não existe opção RAW/Text no seletor de Body (NONE, JSON, GRAPHQL, FORM-DATA, x-www-form-urlencoded, BINARY).

### [MÉDIO] Importar JSON inválido não mostra nada ao usuário
- Passos: Importar um arquivo `{isto não é json`.
- Esperado: aviso visível.
- Obtido: nada acontece na tela; a mensagem vai só para o log interno (Console da resposta, que nem está visível na tela do workspace).
- Provável causa: `useColecao.ts:256` (`addLog('error', …)` sem toast).

### [MÉDIO] Histórico aparece vazio depois de recarregar
- Passos: 1. Enviar várias requisições. 2. Recarregar a página. 3. Aba Histórico.
- Obtido: "Nenhuma requisição feita recentemente", embora o localStorage tenha 17 + 7 entradas. Só aparecem depois de selecionar um workspace; não há indicação de que o histórico é por workspace.

### [MÉDIO] Variável inexistente e JSON inválido enviados sem aviso
- Passos: Body JSON `{"x": {{base_url_inexistente}}, ` (inválido e com var inexistente) e header herdado `Bearer {{token_acesso}}` sem a var definida. Enviar.
- Obtido: tudo enviado literalmente (`Authorization: Bearer {{token_acesso}}`), sem destaque de var não resolvida nem aviso de JSON inválido.

### [MÉDIO] Menu "..." da árvore não fecha ao clicar fora nem com Esc
- Passos: abrir "..." de um workspace; clicar na área principal ou apertar Esc.
- Obtido: menu continua aberto sobre a árvore; só fecha clicando de novo no "...". (Fecha normalmente quando se escolhe um item.)

### [BAIXO] Esc não fecha o modal "Gerador de Snippet" quando o foco está no editor
- Obtido: precisa clicar no X. Esc também não fecha o menu de contexto (acima).

### [BAIXO] Erros de rede genéricos
- "Failed to fetch" / "ERR/000" para servidor fora do ar e para bloqueio CORS (ex.: postman-echo.com no modo navegador). Nenhuma dica de que no navegador o CORS bloqueia e que o app desktop resolve. O header padrão `Content-Type: application/json` em GET sem body força preflight CORS desnecessário.

### [BAIXO] Layout em 375 px
- Sem layout responsivo: barra lateral ocupa quase a tela e o conteúdo é cortado à direita. (Aceitável se o alvo é só desktop.)

### [BAIXO] Coerência/texto
- `pm.expect(x).toBe()` não existe ("toBe is not a function") — só estilo chai (`to.equal/eql`). Correto para Postman, mas a barra de API mostra só `aurafetch.expect`, então o usuário mistura.
- Rótulo "x-www-form-urlencoded" em minúsculas ao lado de "FORM-DATA", "BINARY" (regra do projeto é `toUpperCase()`).
- Campo com ícone de relógio "5000" ao lado do play é "Intervalo em milissegundos" (repetição); parece timeout. Falta rótulo visível.
- Ao abrir uma requisição a aba inicial é sempre "Auth", não Params/Body.
- Trocar de requisição apaga a resposta mostrada (não é guardada por requisição).
- Coleção Postman importada fica com pasta redundante de mesmo nome dentro do workspace.
- O botão "Gerar Template CRUD" só aparece na tela inicial vazia (sem item selecionado); difícil de achar depois.
- Overlay "Processando… / Cancelar" cobre a tela inteira depois de ~1 s, impedindo navegar enquanto espera.
- O Console da resposta registra o header `Authorization` completo (Basic/Bearer) em texto.

## Medições
| Métrica | Valor |
|---|---|
| Carregamento inicial (dev, 1º acesso) | DOMContentLoaded 282 ms, load 1157 ms, FCP 1180 ms, 136 recursos |
| Recarregamento (cache quente) | DOMContentLoaded 224 ms, load 271 ms, ~77 KB transferidos |
| Troca entre requisições (clique até render) | 8–9 ms (6 trocas) |
| Resposta grande jsonplaceholder /photos (1015 KB) | 586 ms de rede; maior bloqueio da thread principal 31 ms; nenhuma tarefa > 100 ms |
| localStorage após resposta de 1 MB | coleção 3,7 KB (resposta não é gravada) |

## O que funcionou
- Criar/duplicar/renomear (nome de 200+ chars com acento, emoji e `<b>` exibido como texto e truncado; nome vazio rejeitado), excluir com diálogo de confirmação, arrastar requisição para pasta de outro workspace.
- Busca (case-insensitive, estado "Nenhum resultado encontrado").
- Métodos, query params sincronizados com a URL (acentos/emoji codificados), path params `:id`, vars de ambiente e globais `{{var}}` na URL e query.
- Auth herdada da pasta: Bearer e Basic (UTF-8 correto em `usuárioteste:x:y`).
- FORM-DATA com chave `a&b=c` e valor `São Paulo + 100%`.
- URL vazia e URL inválida: mensagem "URL resolvida aparentemente é inválida".
- Resposta HTML com `<script>` e `<img onerror>`: mostrada como texto, nada executa.
- Script `while(true){}`: UI continua responsiva (Web Worker) e após ~30 s o teste aparece como falha "tempo esgotado".
- aurafetch.test/expect, pm.test + `pm.expect(...).to.equal`, `pm.response.code`, aba Testes com contagem (ex.: 2/4) e erros por teste.
- Ctrl+Enter envia; Cancelar aborta ("Requisição abortada pelo usuário").
- Runner do workspace (5 requisições importadas do Postman, 5 OK, teste 1/1) e Runner do template CRUD (falha esperada: aponta para 127.0.0.1:3333).
- Importação Postman v2.1: pastas, query, headers, auth bearer de coleção, basic por requisição, script de teste `pm.response.to.have.status`.
- Gerar snippet cURL com escape correto de aspas simples (`'it'\''s $HOME \`id\`'`).
- WebSocket wss://echo.websocket.org: conectar, enviar com Enter (acento/emoji), eco recebido, desconectar.
- Persistência: tudo sobrevive ao recarregar, inclusive edição feita imediatamente antes do reload.

## Não testado
- Exportar (gera download; não baixei arquivos).
- Body BINARY (upload de arquivo), OAuth 2.0, API Key, GraphQL.
- Runner de pasta isolada (só o do workspace), opções Iterações/Atraso/Parar na primeira falha.
- Rede desligada; foco por teclado (Tab) em toda a interface; app desktop (Tauri).

## Sugestões de UX
- Painel de resposta com largura proporcional (ex.: 50%) e limite máximo da requisição pela janela.
- Diálogo "Substituir / Mesclar" ao importar e toast de sucesso/erro na importação.
- Destacar `{{vars}}` não resolvidas na URL/headers/body e validar JSON antes de enviar.
- Ajustar Content-Type automaticamente ao trocar o tipo de body; adicionar tipo RAW/Text.
- Histórico global (ou indicar de qual workspace é).
- Fechar menus com clique fora/Esc; mensagem específica para CORS no modo navegador.
