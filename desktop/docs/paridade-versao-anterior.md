# Paridade: AuraFetch anterior × AuraFetch desktop (Aylis)

**Versão anterior:** a que os colegas testaram.
- App React + Tauri, `main`, tag `v1.4.0`, código em `src/` e `src-tauri/` na raiz.
- A refatoração web `refactor/web` (pasta irmã `AuraFetch-web`) acrescenta:
  - testes pós-resposta;
  - Runner;
  - import do Postman;
  - Python no snippet.
- As tags `v1.0.0`…`v1.3.2` são da mesma linha. Não existe versão Electron.

**Versão nova:** `desktop/` (Aylis 0.26 + Rust), branch `feat/desktop-aylis`. Esta branch acrescenta os itens marcados com **(novo)**.

**Legenda:**
- ✅ tem e funciona;
- 🟡 tem com limite;
- ❌ não tem.

Na coluna "Anterior", "bug" quer dizer que o recurso existia mas quebrava (detalhes na seção 3).

## 1. Inventário da versão anterior (v1.4.0)

### Tela e navegação
- Barra lateral com a árvore e o histórico. Área principal com a barra de URL, as abas da requisição e a resposta redimensionável.
- **Uma requisição ativa por vez**, sem abas de requisições abertas.
- **Abas da requisição:** Params, Query, Auth, Headers e Body.
- **Abas da resposta:** Resposta, Headers e Console.
- **Tela do workspace:** Ambientes, Variáveis Globais e Resumo. O Resumo mostra estatísticas e o timeout global, que **não persiste**.
- **Tela da pasta:** Autenticação, Headers, Variáveis e Script (editor e console).
- **Tela inicial:** "Novo Workspace" e "Gerar Template CRUD + Login Automático".
- **Disparo em loop:** a cada N ms, com mínimo de 100.
- **Overlay:** aparece depois de 3 s, com Cancelar.
- **Atalhos:**
  - Ctrl/Cmd+Enter envia;
  - Enter na URL envia;
  - Enter no campo do WS envia a mensagem.

### Coleções e persistência
- Árvore workspace › pasta › requisição.
- Ações:
  - criar workspace, pasta, requisição HTTP e WS;
  - renomear inline;
  - duplicar requisição (cópia rasa: os arrays são compartilhados);
  - mover por arrastar;
  - excluir com confirmação;
  - buscar por nome.
- **localStorage:** `aurafetch_collection_v2` guarda a árvore e `aurafetch_globals` as globais. Grava a cada tecla.
- **Migração** de `aurafetch_workspaces`, `aurafetch_collection`, `aurafetch_envs` e `aurafetch_env_active`.
- Resposta e logs **não persistem** e somem ao trocar de nó.

### Ambientes e variáveis
- Ambientes por workspace, com um ativo, e variáveis globais e de pasta.
- `{{var}}` com precedência pasta → ambiente → global. Variáveis aninhadas resolvem em até 5 passadas.
- As variáveis valem em: URL, path params, query, headers, auth, JSON, GraphQL, urlencoded e campos texto do form-data.

### Scripts
- O setup script da pasta roda pelo botão **Executar**, nunca sozinho.
- API do script:
  - `aurafetch.setEnv(k, v)`: grava no ambiente ativo, ou nas globais se não houver um;
  - `aurafetch.setVar(k, v)`: grava na pasta;
  - `aurafetch.log`;
  - `fetch` e `tauriFetch`, com `{{}}` aplicado.
- O script roda por `new AsyncFunction`, sem sandbox e sem timeout.
- Não há pré nem pós-script por requisição, nem asserts (a `refactor/web` acrescenta `testScript`, `aurafetch.test/expect` e a compatibilidade `pm.*`).

### Auth
- Tipos: none, inherit (padrão: sobe até a pasta), Bearer, Basic e API key (no header ou na query).
- **Basic:** usa `btoa`, que quebra com acento.
- **"OAuth 2.0 (Flow)":** só usa o Access Token colado. Não há grant nenhum.

### Headers e parâmetros
- Tabela chave/valor/ligado, com sugestões. Os padrões são `Content-Type` e `Accept` JSON.
- Header com valor vazio é descartado.
- Headers herdados das pastas.
- A query sincroniza nos dois sentidos com a URL.
- Path params `:id` e `{id}`.

### Corpo
- **json:** CodeMirror; põe o Content-Type se faltar.
- **graphql:** `{query, variables}`.
- **urlencoded.**
- **form-data:** texto ou arquivo, um arquivo por campo e vários campos.
- **binary.**
- **none.**
- Não há corpo raw, texto ou XML.
- O corpo só vai em POST, PUT, PATCH e DELETE.
- Arquivos:
  - no desktop, o caminho vem do diálogo e os bytes do `plugin-fs` (até 50 MB);
  - na web, de um `File`.

### Envio
- `plugin-http` do Tauri (reqwest); na web, `fetch`.
- Timeout de 30 s, configurável no workspace mas sem persistir.
- Cancelar por `AbortController`.
- Redirect, cookies, proxy, TLS e gzip não são configuráveis.
- Métodos: GET, POST, PUT, PATCH, DELETE e WS. Faltam HEAD e OPTIONS.

### Resposta
- Status e tempo. Não mostra o tamanho.
- Headers.
- Visualização:
  - imagem em `<img>`;
  - PDF em `<iframe>`;
  - HTML em `<iframe srcDoc>` **sem sandbox**;
  - binário só com "Conteúdo binário" e um botão de baixar;
  - texto e JSON no CodeMirror;
  - sem áudio, vídeo e hex.
- Copiar.
- Baixar como `response_<nome>.<ext>`, com uns 45 tipos MIME mapeados.

### Histórico, console, código, import/export e WebSocket
- **Histórico:** 50 entradas por workspace. Abre a requisição, mas não restaura a resposta. Tem Limpar.
- **Console:** tipos log, error, warn, info e success. Copiar e limpar. Sem limite de tamanho.
- **Snippet:** cURL, Fetch e Axios, **só com corpo JSON**.
- **Import:** só o próprio formato, que **substitui** a coleção. Não importa cURL nem Postman.
- **Export:** `aurafetch_workspace.json` = `{collection, globals}`, com senhas e tokens em texto puro.
- **WebSocket:** pelo plugin do Tauri. Texto apenas; binário vira "[Binary Message]". As mensagens vão para o localStorage sem limite. Uma conexão por vez.

## 2. Comparação: recurso × anterior × nova

### Coleção, ambientes e variáveis

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| Árvore workspace › pasta › requisição | ✅ | ✅ | paridade |
| Criar, renomear, excluir com confirmação | ✅ | ✅ | paridade |
| Duplicar | 🟡 cópia rasa | ✅ cópia funda, ids novos | melhor |
| Mover na árvore | ✅ arrastar | 🟡 | ver seção 4 |
| Buscar na árvore | ✅ | ❌ | falta |
| Persistência | localStorage, a cada tecla | arquivo JSON 0600 com pausa; segredos no chaveiro | melhor |
| Ambientes e ambiente ativo | ✅ | ✅ + **ambiente por requisição** (combo ao lado do método, "Herdar: X") e **padrão por pasta**; valores da pasta só para um ambiente ("Valores para") | paridade + novo |
| Produção | ❌ | ✅ caixa "Produção" no ambiente (ou nome com prod): faixa vermelha na requisição e confirmação antes de POST/PUT/PATCH/DELETE | novo |
| Globais e variáveis de pasta | ✅ | ✅ **formulário** (grade chave/valor/descrição/secreta, + Variável, Excluir) em globais, ambiente e pasta; "Editar como texto" como alternativa | paridade + novo |
| Autocompletar e valor resolvido | ❌ | ✅ `{{` abre a lista com valor (secretas mascaradas) e nível; a dica da URL mostra o valor de cada `{{}}` e de onde vem | novo |
| `{{var}}` aninhada e precedência | ✅ pasta > ambiente | ✅ ambiente > pasta, como no Postman | paridade (ordem documentada) |
| Variável secreta | ❌ | ✅ (`!chave` vai para o chaveiro) | novo |

### Requisição

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| GET/POST/PUT/PATCH/DELETE | ✅ | ✅ | paridade |
| HEAD/OPTIONS | ❌ | ✅ | melhor |
| Query, headers, path params | 🟡 bugs: query duplicada, `:id` casa `:idUser` | ✅ | corrigido |
| Headers herdados da pasta | bug (só o 1º ramo) | ✅ | corrigido |
| Auth Bearer, Basic, API key, herdar | 🟡 Basic quebra com acento | ✅ UTF-8 | corrigido |
| OAuth 2 | 🟡 só o token colado | ✅ token colado e **client credentials (novo)**: Basic e, se recusar, no corpo | melhor |

### Corpo

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| JSON e GraphQL | 🟡 JSON inválido nas variáveis = "erro de rede" | ✅ erro com linha e coluna | corrigido |
| urlencoded | 🟡 mandava os campos de arquivo | ✅ | corrigido |
| form-data com vários arquivos | bug: todo arquivo como octet-stream; `File` virava `{}` ao recarregar | ✅ **tipo por extensão (novo)**, bytes intactos, caminho guardado, nome escapado | corrigido |
| Binário | bug (o mesmo `File` perdido) | ✅ **Content-Type pela extensão (novo)** | corrigido |
| Texto e XML | ❌ | ✅ | melhor |
| Arquivo que sumiu do disco | erro em inglês ou "arrayBuffer is not a function" | ✅ mensagem com o nome do arquivo | corrigido |

### Envio

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| Timeout | 🟡 só global, não persiste | ✅ 30 s e **por requisição (novo)** | melhor |
| Cancelar | ✅ | ✅ fecha o socket de verdade | paridade |
| Redirects | padrão do reqwest | ✅ seguir sim/não e máximo **(novo)**; credenciais não vazam de host | melhor |
| Cookies | ❌ | ✅ **pote por workspace (novo)**: Domain, Path, Secure, Max-Age, Expires, e o Set-Cookie no redirect | novo |
| Proxy | ❌ | ✅ HTTP/HTTPS por requisição ou `HTTP(S)_PROXY` **(novo)**; SOCKS recusado com mensagem | novo |
| TLS inseguro opcional | ❌ | ✅ por requisição **(novo)**; CA do sistema e `SSL_CERT_FILE` | novo |
| gzip, deflate, br | implícito | ✅ gzip e **br (novo)**, descomprimidos | paridade |

### Resposta

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| Status, tempo e tamanho | 🟡 sem tamanho | ✅ | melhor |
| Prévia de imagem | ✅ (base64 em memória) | ✅ bytes direto; **sem Content-Type ou octet-stream reconhecido pela assinatura (novo)** | melhor |
| PDF | ✅ iframe | 🟡 hex, mais Salvar e **Abrir no app do sistema (novo)** | ver seção 4 |
| Áudio e vídeo | bug: bytes corrompidos como texto | ✅ bytes intactos, tipo `audio`/`video`, Salvar `.mp3` etc. **(novo)** | corrigido |
| HTML | 🟡 iframe sem sandbox, roda script | ✅ código com realce, nada executa | mais seguro |
| Binário | 🟡 só "Conteúdo binário" | ✅ **hex com ASCII, 4 KB (novo)** | melhor |
| Charset | UTF-8 forçado | ✅ **charset do Content-Type (latin1, windows-1252…) (novo)** | melhor |
| Salvar resposta em arquivo | ✅ 45 tipos | ✅ extensão pela **tabela MIME (novo)** e pela assinatura | paridade |
| Download grande | ❌ (tudo em memória) | ✅ **direto no arquivo, sem limite, com progresso e Cancelar (novo)** | novo |
| Resposta acima de 50 MB | trava | 🟡 corta em 50 MB e avisa; para mais, use Baixar | melhor |

### Testes e scripts

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| Setup script da pasta (JS) | ✅ manual, sem sandbox | ✅ **scripts JavaScript opcionais** (aba Scripts da pasta e da requisição, Antes do envio / Depois da resposta), desligados por padrão em cada workspace; processo isolado sem rede, arquivo nem processo, até 30 s, 512 MB e 10 s de CPU; API `pm.*` e `aurafetch.*`. O Runner declarativo continua | paridade (mais seguro) |
| Exemplos prontos | ❌ | ✅ "Inserir exemplo…": login → token, renovar token (validade e aviso), HMAC, paginação, extrair id, header com hora | novo |
| Pré e pós-scripts por requisição, testes e asserts | ❌ (só na `refactor/web`) | ✅ **aba Testes (novo)**: `definir` antes; `espera …` e `x = json …` depois | novo |
| Runner de coleção | ❌ (só na `refactor/web`) | ✅ repetir, intervalo, parar na falha, relatório JSON | novo |

### Histórico, console e código

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| Histórico | ✅ 50 | ✅ | paridade |
| Console | 🟡 sem limite | ✅ 500 linhas | melhor |
| Snippet | 🟡 cURL, Fetch, Axios, só JSON | ✅ cURL, fetch, Python, **axios, Go e Rust reqwest (novo)**, com qualquer corpo | melhor |

### Importar e exportar

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| Importar o formato próprio | 🟡 substitui tudo | ✅ junta, com ids novos; aceita o JSON do React | melhor |
| Importar cURL | ❌ | ✅ | novo |
| Importar Postman v2.1 | ❌ (só na `refactor/web`) | ✅ com auth, variáveis e scripts convertidos | novo |
| Importar Insomnia v4 | ❌ | ✅ **(novo)**: ambientes base e sub, pastas, auth, multipart | novo |
| Importar OpenAPI 3 e Swagger 2 (JSON/YAML) | ❌ | ✅ **(novo)**: pastas por tag, `base_url`, path, query e header params, exemplo do corpo, multipart com arquivo | novo |
| Exportar | ✅ segredos em texto puro | ✅ 0600, confirma antes de substituir | melhor |

### Outros

| Recurso | Anterior | Nova | Status |
|---|---|---|---|
| WebSocket | 🟡 só texto | ✅ ws e wss, uma conexão por vez | paridade |
| Atalhos | Ctrl+Enter e Enter | ✅ Ctrl+Enter, Enter, Esc, Delete, Ctrl+K e Ctrl+1…9 | melhor |
| Loop de disparo | ✅ | 🟡 pelo Runner (`repetir N` + `intervalo`) | substituído |
| Template CRUD + login | ✅ | ✅ requisição de exemplo; o Runner cobre o login | paridade |

## 3. Bugs de arquivo e imagem da versão anterior, e o que mudou

1. **`File` perdido ao recarregar e no export.**
   - Na anterior, `webFile` passava por `JSON.stringify` e virava `{}`. O envio quebrava com "arrayBuffer is not a function".
   - Agora só o caminho é guardado e os bytes são lidos na hora do envio. Se o arquivo sumiu, a mensagem cita o nome dele.
2. **Multipart sempre octet-stream.**
   - Agora cada parte leva o tipo pela extensão (`foto.png` → `image/png`, `contrato.PDF` → `application/pdf`).
   - Nome de campo e de arquivo com aspas ou quebra de linha é escapado.
3. **Áudio e vídeo corrompidos.**
   - Agora a resposta é sempre lida como bytes e classificada como `audio` ou `video`.
   - O Salvar grava os bytes intactos.
4. **Resposta binária em base64 na memória.**
   - Agora os bytes ficam crus.
   - Acima de 1 MB, só as 2 últimas respostas guardam o corpo.
   - Para arquivos grandes há o download direto em disco.
5. **Imagem sem Content-Type ou com octet-stream.**
   - Agora a assinatura reconhece PNG, JPEG, GIF, WebP, BMP, PDF, ZIP, gzip, MP3, Ogg, FLAC, WAV, MP4 e WebM.
6. **HTML executava script dentro do app.** Agora o HTML é mostrado como código.

Os testes automáticos estão em `desktop/rust/tests/http_arquivos.rs` e rodam contra um servidor local em 127.0.0.1, com dados fictícios:
- multipart com 2 arquivos e texto;
- corpo binário;
- arquivo ausente;
- respostas image/png, PNG sem tipo e com octet-stream, octet-stream, PDF e áudio;
- gzip e chunked;
- latin1;
- redirect seguido, desligado e em laço;
- 404 e 500;
- prazo por requisição;
- proxy SOCKS recusado;
- cookie do login no redirect;
- OAuth 2 client credentials;
- download de 60 MB em arquivo com progresso e Cancelar.

Os imports estão em `tests/http_importar_outros.rs`.

## 4. O que um dev espera de um cliente HTTP e ainda falta

| Item | Situação |
|---|---|
| Prévia de PDF dentro do app | O Aylis não tem visualizador de PDF. Fica o botão Abrir no app do sistema. |
| Player de áudio e vídeo dentro do app | Depende do componente de mídia do Aylis. Por enquanto: Abrir e Salvar. |
| Proxy SOCKS | Exigiria a feature `socks-proxy` do ureq (dependência nova). |
| Certificado de cliente (mTLS) | Não feito. |
| OAuth 2 authorization code / PKCE | Não feito. Só client credentials e token colado. |
| Abas de requisições abertas | Não feito. Na anterior também não havia. |
| Buscar na árvore e arrastar para mover | Não feito. |
| Exportar para Postman | Não feito (o export é o JSON do AuraFetch). |
| Brotli sem teste automático | O teste local de br não existe porque não há codificador sem dependência nova. O gzip tem teste. |

## 5. Na tela

- **Aba Opções** da requisição: timeout, seguir redirecionamentos e máximo, TLS inseguro, proxy, cookies.
- **Aba Testes**: o roteiro e o placar do último envio.
- **Auth OAuth 2**: Access Token URL, Client ID, Client Secret, Scope e o botão **Obter token**. O segredo e o token ficam no chaveiro.
- **Resposta**: **Baixar…**, direto para arquivo com progresso no status (clicar de novo cancela), e **Abrir** (PDF, áudio, vídeo, binário), num temporário 0600 aberto sem shell.
- **Workspace**: a **aba Cookies** com a lista e o botão Limpar.
- **Form-data**: o Escolher… aceita vários arquivos de uma vez.

Teste de tela: `rust/tests/http_opcoes_tela.rs`. Fotos em `docs/design/desktop/paridade-http/`.

## 6. Inventário linha a linha (código da v1.4.0 e da `refactor/web`)

Fonte: o código no git (`main` = v1.4.0, `refactor/web`), item por item. Legenda: ✅ tem · 🟡 parcial ou trocado por decisão · ❌ falta · ➖ não se aplica.

| Área | Recurso | Onde estava | Na versão nova | Status |
|---|---|---|---|---|
| Layout | Troca de modo HTTP Client / Dev Tools | SidebarModeSwitch.tsx; App.tsx:191 `mode` (main) | Trilho com HTTP e as 8 ferramentas | ✅ |
| Layout | Logo "AuraFetch" clicável | CollectionTree.tsx:236 (main) | — | ➖ não necessário |
| Layout | Divisor arrastável entre requisição e resposta | App.tsx:239-263, 1961 `.resizer` (main) | `splResposta` (e o da coleção `splColecao`) | ✅ |
| Layout | Overlay "carregando" | App.tsx:2116; useRequest.ts:279 (main) | Estado "Carregando" na resposta e Enviar vira Cancelar | ✅ |
| Boas-vindas | Tela sem nó selecionado | App.tsx:974-990 (main) | `estVazio`; o template fica no botão de livro da coleção | ✅ |
| Boas-vindas | Template CRUD | useRequest.ts:83 `generateCrudExample` (main) | `btnTemplateCrud` (ícone de livro): workspace DEV/PROD, Login que guarda o token, pasta Bearer com o CRUD | ✅ |
| Árvore | Busca/filtro | CollectionTree.tsx:243-250, 343-363 (main) | `edtBusca`: nome ou URL, mantém os pais abertos | ✅ |
| Árvore | Abas Coleções / Histórico com contadores | CollectionTree.tsx:255-288 (main) | Histórico na tela do workspace | 🟡 sem contadores |
| Árvore | Novo Workspace | CollectionTree.tsx:295, 303-318; useCollection.ts:134 (main) | Cria ao incluir sem workspace; importar cria outro | 🟡 sem botão próprio |
| Árvore | Exportar / Importar | CollectionTree.tsx:296-300 (main) | `btnExportar`/`btnImportar` (+ cURL) | ✅ |
| Árvore | Ícones e etiquetas | CollectionTree.tsx:133-152 (main) | Ícones na árvore e método na linha | ✅ |
| Árvore | Expandir/recolher | CollectionTree.tsx:122-131; useCollection.ts:162 `toggleFolder` (main) | `on_expand`/`on_collapse` guardam `expanded` | ✅ |
| Árvore | Selecionar nó | CollectionTree.tsx:117; App.tsx:204 `switchActiveNode` (main) | A resposta fica guardada por requisição | ✅ melhor |
| Árvore | Renomear inline | CollectionTree.tsx:154-175; useCollection.ts:388-422 (main) | Duplo clique na árvore ou menu → campo de renomear (Enter/saída confirma, Esc cancela, vazio não troca) | ✅ |
| Árvore | Menu de ações "⋯" (não é botão direito) | CollectionTree.tsx:178-220 (main) | Botão ⋯ e botão direito na árvore: Renomear, Duplicar, Copiar como cURL, Mover para cima/baixo/fora da pasta, Excluir | ✅ melhor |
| Árvore | Nova Requisição | useCollection.ts:200 `addRequestToFolder` (main) | `btnNovaRequisicao` | ✅ |
| Árvore | Nova Conexão WS | useCollection.ts:220 (main) | Método WS no combo | ✅ |
| Árvore | Nova Pasta | useCollection.ts:175 (main) | `btnNovaPasta` | ✅ |
| Árvore | Duplicar | useCollection.ts:248 `cloneRequest` (main) | `btnDuplicar` | ✅ |
| Árvore | Duplicar com ids novos | colecao/arvore.ts:116 `copiarRequisicao` (refactor/web) | `btnDuplicar` (ids novos) | ✅ |
| Árvore | Excluir com confirmação | CollectionTree.tsx:418-433; useCollection.ts:364 (main) | Barra de confirmação `pnlConfirma` | ✅ |
| Árvore | Arrastar e soltar: início | CollectionTree.tsx:67-75 (main) | Eventos de ponteiro na árvore (`arvore.rs`) | ✅ |
| Árvore | Arrastar e soltar: zonas | CollectionTree.tsx:83-97 (main) | Pasta: quarto de cima/meio/de baixo; requisição: metade | ✅ |
| Árvore | Arrastar e soltar: solta | CollectionTree.tsx:106-116; useCollection.ts:284 `handleDrop` (main) | `modelo::mover`; dentro do workspace também vale | ✅ (sem o bug) |
| Árvore | Soltar na área vazia = raiz | CollectionTree.tsx:322-341 (main) | Ignorado (pasta/requisição não vão para fora de workspace) | ✅ de propósito |
| Árvore | Proteção contra ciclo | useCollection.ts:313-325 (main) | `modelo::mover` recusa com aviso | ✅ |
| Árvore | Arrastar e soltar (reescrito) | colecao/ArvoreNo.tsx `posicaoNoItem`; arvore.ts:85 `moverNo` (refactor/web) | Mesmas regras | ✅ |
| Árvore | Esc fecha o menu "⋯" | ColecaoSidebar.tsx:51 (refactor/web) | Esc fecha o menu | ✅ |
| Workspace | Tela do workspace | App.tsx:991-1215 (main) | `pnlWorkspace`: Ambientes, Globais, Histórico, Cookies, Runner | ✅ |
| Workspace | Ambientes: lista e editor | App.tsx:1042-1150 (main) | Combo de ambientes, nome, Novo/Excluir, variáveis | ✅ |
| Workspace | Resumo | App.tsx:1171-1213 (main) | Aba Resumo: itens na raiz, pastas, requisições, ambientes, histórico e o ambiente ativo | ✅ |
| Opções | Timeout de requisições | App.tsx:221, 1202 (main) | Por requisição na aba Opções (salvo) | ✅ melhor |
| Opções | Runner (botão Executar) | WorkspaceTela.tsx:57; PastaTela.tsx:82 (refactor/web) | Aba Runner da pasta e do workspace | ✅ |
| Pasta | Tela da pasta | App.tsx:1216-1420 (main) | `pnlPasta`: Auth, Headers, Variáveis, Runner | ✅ |
| Pasta | Auth da pasta | App.tsx:1278-1307 (main) | `cmbAuthPasta` | ✅ |
| Pasta | Headers da pasta | App.tsx:1310 (main) | `memHeadersPasta` | ✅ |
| Pasta | Variáveis da pasta | App.tsx:1320 (main) | `memVariaveisPasta` (`!chave` = secreta) | ✅ |
| Pasta | Script (setup) | App.tsx:1330-1418; useRequest.ts:621 `runFolderScript` (main) | Aba Scripts da pasta (antes/depois de cada requisição dela), com os scripts ligados no workspace; e o Runner | ✅ (roda a cada envio, não por botão) |
| Variáveis | Sintaxe `{{chave}}` | useEnvironment.ts:49 `applyVariables` (main) | `Escopo::aplicar`, 5 voltas | ✅ |
| Variáveis | Precedência | useEnvironment.ts:76-95 (main); ambiente/variaveis.ts:22 `criarBuscaDeVariavel` (refactor/web) | `Escopo::valor`: pastas > ambiente > globais | ✅ (corrigido nesta branch) |
| Variáveis | Variável indefinida | useEnvironment.ts:97 (main) | Aviso "Sem valor: {{x}}" na tela e no console | ✅ melhor |
| Variáveis | Pendentes | ambiente/variaveis.ts:55 `variaveisPendentes` (refactor/web) | `Pedido::sem_valor` | ✅ |
| Variáveis | `enabled` nas variáveis | variaveis.ts:19 (refactor/web) | `#` desliga a linha | ✅ |
| Variáveis | Globais | RequestContext.tsx:170; App.tsx:1154 (main) | Aba Globais | ✅ |
| Variáveis | Secretas | — | `!chave` vai para o chaveiro do sistema | ✅ novo |
| Requisição | Barra de URL | App.tsx:1424-1503 (main) | Método (com HEAD/OPTIONS/WS), URL, Enviar/Cancelar | ✅ |
| Requisição | Loop automático | App.tsx:234, 266-285, 1484-1500 (main) | Opções → "Repetir o envio a cada (ms)", Iniciar/Parar; para ao trocar de item | ✅ |
| Requisição | Cancelar | useRequest.ts:75 `cancelReq` (main) | Cancelar fecha o socket | ✅ |
| Requisição | Sincronização URL ↔ Query | App.tsx:74-114, 363-367 (main) | Espelhadas nos dois sentidos (`pares::query_pela_url`/`url_pela_query`): ordem, encoding digitado e linhas desligadas mantidos; sai uma vez só | ✅ |
| Requisição | Path params automáticos | App.tsx:116 `syncUrlToPathParams` (main) | `:id` e `{id}` digitados na URL aparecem em Params (valores mantidos) | ✅ |
| Requisição | Abas | App.tsx:1563-1567 (main) | Params, Headers, Auth, Body, Testes, Opções | ✅ |
| Requisição | Headers | App.tsx:1617-1688 (main) | Editor de linhas com sugestões (Ctrl+Espaço ou ao digitar): nomes comuns e tipos de Content-Type/Accept | ✅ |
| Auth | Tipos da requisição | App.tsx:1596-1601 (main) | `cmbAuth` | ✅ |
| Auth | Bearer | App.tsx:585; useRequest.ts:343 (main) | ✅ | ✅ |
| Auth | Basic | App.tsx:600; useRequest.ts:349 (main) | Senha mascarada | ✅ melhor |
| Auth | API Key | App.tsx:625; useRequest.ts:355 (main) | Header (padrão) ou query | ✅ |
| Auth | OAuth 2.0 | App.tsx:49 `renderOAuth2Fields` (main) | Token colado e client credentials (Obter token) | ✅ melhor |
| Auth | Herança | useRequest.ts:222 `resolveAuth` (main); montarRequisicao.ts:39 (refactor/web) | `auth_herdada` | ✅ |
| Headers | Herança | useRequest.ts:246 `resolveHeaders` (main) | `headers_herdados`: pastas da raiz ao nó, a requisição sobrescreve | ✅ |
| Body | Tipos | App.tsx:1694-1704 (main) | Nenhum, JSON, urlencoded, form-data, binário, GraphQL, texto, XML | ✅ |
| Body | JSON | App.tsx:1709; useRequest.ts:374 (main) | ✅ | ✅ |
| Body | GraphQL | App.tsx:1721-1750 (main) | Query + variáveis | ✅ |
| Body | Form-data | App.tsx:1754-1860 (main) | Linhas `chave = valor` / `arquivo = @caminho`, Escolher… com vários | ✅ |
| Body | urlencoded | App.tsx:1863-1919 (main) | ✅ | ✅ |
| Body | Binary | App.tsx:1921-1944, 536 (main) | Tipo pela extensão | ✅ melhor |
| Body | Limite de arquivo | safeFetch.ts:5 (main) | 50 MB | ✅ |
| Body | Só envia corpo em | useRequest.ts:373 (main) | Qualquer método com corpo | ✅ |
| Envio | Transporte | safeFetch.ts:8 (main) | ureq 3 (rustls) | ✅ |
| Envio | Validação de URL | useRequest.ts:447 (main) | Mensagens específicas | ✅ |
| Scripts | API aurafetch (pasta) | useRequest.ts:632-688 (main) | `modulos/http/script.rs`: `aurafetch.setEnv/getEnv/setVar/getVar/setGlobal/getGlobal/log/test/expect`, logs no console | ✅ |
| Scripts | fetch/tauriFetch no script | useRequest.ts:690 (main) | Sem rede no script (`fetch`/`pm.sendRequest` explicam o motivo); a chamada fica numa requisição da coleção ou num passo do Runner | 🟡 sem rede, por segurança |
| Scripts | API ampliada | script/script.api.ts:167 `rodarCodigo` (refactor/web) | `pm.environment/globals/variables/collectionVariables`, `pm.request` (method, url, headers add/upsert/remove/get, body), `pm.response` (code, status, headers, json, text, responseTime, to.have.status), `pm.test`, `pm.expect` (Chai básico), `pm.info` | ✅ |
| Testes | Script de testes por requisição | RequestModel.testScript; TestesEditor.tsx; useExecucao.ts:92 (refactor/web) | Aba Testes | ✅ |
| Runner | Executar pasta/workspace | runner/*.ts, RunnerModal.tsx (refactor/web) | Runner com relatório | ✅ |
| Resposta | Abas | App.tsx:1974-1987 (main) | Corpo, Headers, Console, Código; placar dos testes na aba Testes da requisição | ✅ |
| Resposta | Barra de status | App.tsx:2003-2018 (main) | Status, tempo, tamanho; Copiar, Salvar…, Baixar…, Abrir | ✅ |
| Resposta | Tamanho | RespostaPainel.tsx:22, 153 (refactor/web) | ✅ | ✅ |
| Resposta | Prévia JSON/texto | App.tsx:2045 (main) | CodeEditor com realce | ✅ |
| Resposta | Prévia imagem | App.tsx:2022 (main) | `imgResposta` com zoom | ✅ |
| Resposta | Prévia PDF | App.tsx:2026 (main) | Resumo (versão, páginas, título) + hex + "Visualizador" (app padrão). Miniatura depende de crate de render (aguardando o ok) | 🟡 limite do Aylis |
| Resposta | Prévia HTML | App.tsx:2030 (main) | "Texto renderizado" (sem script) no combo da resposta + "Navegador" | ✅ |
| Resposta | Binário | App.tsx:2032-2043 (main) | Hex + Salvar/Abrir | ✅ |
| Resposta | Classificação | useRequest.ts:476-525 (main) | + áudio/vídeo e assinatura | ✅ melhor |
| Resposta | Salvar/baixar | useRequest.ts:765 `downloadResponse` (main) | Tabela MIME | ✅ |
| Resposta | Headers | App.tsx:2073 (main) | `memHeadersResposta` | ✅ |
| Resposta | Persistência | App.tsx:342 `handleActiveReqChange` (main) | Últimas respostas por requisição | ✅ melhor |
| Console | Logs | App.tsx:667 `renderConsole` (main) | Console com Limpar e Copiar | ✅ |
| Histórico | Por workspace | useCollection.ts:116; CollectionTree.tsx:367-414 (main) | 100 entradas, Limpar | ✅ melhor |
| Snippet | Modal "Code Snippet Generator" | App.tsx:784-823, 424 (main) | Aba Código: cURL, fetch, Python, axios, Go, Rust | ✅ melhor |
| Atalhos | Ctrl/Cmd+Enter | App.tsx:288-300 (main); RequisicaoTela.tsx:109 (refactor/web) | Ctrl+Enter global | ✅ |
| Atalhos | Enter na URL | App.tsx:1454 (main) | ✅ | ✅ |
| Atalhos | Enter/Esc no renomear e no novo workspace | CollectionTree.tsx:161, 311 (main) | Enter/Esc no renomear | ✅ |
| Atalhos | Enter no WS | App.tsx:1545 (main) | ✅ | ✅ |
| Atalhos | Esc fecha modal | componentes/Modal.tsx:17 (refactor/web) | Esc global fecha o que está aberto | ✅ |
| WebSocket | Conexão WS | useWebSocket.ts (main) | ws/wss, mensagens guardadas | ✅ |
| Import | Formatos aceitos | useCollection.ts:450 (main) | AuraFetch, React, Postman, Insomnia, OpenAPI, cURL | ✅ melhor |
| Import | Postman v2.0/2.1 | colecao/importarPostman.ts (refactor/web) | Herança, variáveis de coleção, pastas aninhadas, src múltiplo | ✅ |
| Import | Confirmação e validação | useColecao.ts:232 (refactor/web) | Importar acrescenta workspace; erros em português | ✅ |
| Export | Arquivo | useCollection.ts:424 (main) | Export do workspace aberto, sem segredos | ✅ |
| Formato | CollectionNode | types/index.ts:82 (main) | Mesmo formato (lido e gravado) | ✅ |
| Formato | workspaceConfig | types:94 | + cookies | ✅ |
| Formato | folderConfig | types:88 | Mesmo formato | ✅ |
| Formato | RequestModel | types:53 | + options, testScript | ✅ |
| Formato | Não salvos | persistencia.ts:123 (refactor/web) | Caminho do arquivo salvo, nunca bytes | ✅ |
| localStorage | Chaves | RequestContext.tsx:68-196 (main) | `workspace.json` 0600 na pasta de dados; segredos no chaveiro | ✅ |
| localStorage | Gravação com atraso | http.estado.tsx:43-93 (refactor/web) | `tmrGravar` 800 ms | ✅ |
| Coleção inicial | Primeira execução | RequestContext.tsx:28 (main) | Workspace de exemplo com `base_url` | ✅ |
| Fora do escopo | DevTools | src/components/devtools/* (main) | As 14 ferramentas portadas (fora do HTTP) | ➖ |

## 7. Scripts da versão anterior × Runner

| Caso de uso do script antigo | Equivalente na versão nova | Status |
|---|---|---|
| Login e guardar o token (`aurafetch.setEnv('token', r.token)`) | Passo `Login` + `token = json access_token -> ambiente` (Runner e aba Testes) | ✅ |
| Guardar na pasta (`setVar`) | `x = json campo -> pasta` | ✅ |
| Header dinâmico com o token | `Authorization: Bearer {{token}}` ou auth Bearer herdada da pasta | ✅ |
| Timestamp / data ISO | `{{$timestamp}}`, `{{$timestampMs}}`, `{{$isoTimestamp}}` | ✅ |
| Id e número aleatórios | `{{$uuid}}`, `{{$randomInt}}` | ✅ |
| Hash e assinatura | `{{$sha256 x}}`, `{{$sha1 x}}`, `{{$md5 x}}`, `{{$hmacSha256 chave\|texto}}`, `{{$base64 x}}` (aceitam `{{var}}` dentro) | ✅ |
| Asserções (`expect`, `pm.test`) | `espera status = 200`, `espera json x = 7`, `espera header H contém y`, `espera tempo < 500` | ✅ |
| `aurafetch.log` | Console (cada passo e extração) | ✅ |
| Lógica condicional, laços, cálculo arbitrário | Aba Scripts (JS opcional, ligado por workspace) | ✅ |
| `fetch` livre dentro do script | — (o script não tem rede: a chamada fica numa requisição ou no Runner) | 🟡 de propósito |
| Scripts dentro do Runner | O Runner roda os passos declarativos; os scripts JS rodam no envio pela tela | 🟡 |

## 8. Limites do Aylis 0.26 que pesam aqui

- O Aylis tem `DocViewer` (PDF pelo HayroPdf) e `WebView`, mas aqui não dá para ligar sem baixar nada: o pacote `aylis-docview` não está no cache local, e o `WebView` precisa das bibliotecas de desenvolvimento do WebKitGTK, que não estão instaladas. Por isso o HTML aparece como código ou texto renderizado (sem CSS nem script) e abre no navegador, e o PDF mostra o resumo e abre no visualizador do sistema.
- O TreeView não tem edição no próprio item nem botão por linha: o renomear é um campo logo acima da árvore e o "⋯" fica na barra da coleção (mais o botão direito).
- O arrastar é feito por eventos de ponteiro, porque o Aylis não solta no próprio controle de origem.

