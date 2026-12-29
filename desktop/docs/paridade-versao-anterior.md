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
| Ambientes e ambiente ativo | ✅ | ✅ | paridade |
| Globais e variáveis de pasta | ✅ | ✅ | paridade |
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
| Setup script da pasta (JS) | ✅ manual, sem sandbox | 🟡 virou o **Runner declarativo** (decisão do Eder); os scripts são convertidos em parte | substituído |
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
