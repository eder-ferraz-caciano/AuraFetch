# AuraFetch — Análise prévia (diagnóstico)

> Data: 2026-12-17 · Versão analisada: 1.4.0 (commit `98ea6d6`, branch `main`)
> Escopo: só diagnóstico. Nenhum código foi alterado.

---

## 1. O que o app faz

Cliente de API desktop (alternativa leve ao Postman/Insomnia) feito com Tauri 2 + React. Funciona também como web app (deploy no GitHub Pages via `.github/workflows/deploy.yml`), com fallbacks quando não está no Tauri.

Funcionalidades principais:

- **HTTP:** todos os métodos, body JSON / form-data / urlencoded / binary / GraphQL, auth (Bearer, Basic, API Key, OAuth2, herança por pasta), coleções e pastas com drag & drop, histórico, snippets (cURL etc.), import/export de coleção, download de resposta, visualização de JSON/HTML/imagem/PDF.
- **Ambientes e variáveis:** `{{var}}`, variáveis globais, ambientes (DEV/STAGING/PROD).
- **Scripts pré-requisição:** JS por pasta com a API `aurafetch.setEnv/setVar/log` (executado via `AsyncFunction`).
- **WebSocket:** cliente WS (plugin Tauri).
- **DevTools (~20 ferramentas):** UUID, Base64, Hash, JWT (decode/encode), JSON↔YAML, Regex, Diff, URL encode, Cron, Senha, CPF/CNPJ, QR Code, Código de barras, Impressora de etiquetas, IP Info, DNS, Ping, e uma **câmera RTSP/ONVIF** (stream via ffmpeg, snapshot e PTZ).

Persistência 100% em `localStorage`.

---

## 2. Stack e versões

| Camada | Tecnologia | Instalada | Última |
|---|---|---|---|
| Runtime desktop | Tauri 2 (Rust) | tauri 2.10 / CLI 2.10.0 | CLI 2.13.1 |
| Frontend | React / React DOM | 19.2.4 | 19.3.1 |
| Linguagem | TypeScript | 5.9.3 | 7.1.2 |
| Bundler | Vite | 7.3.1 | 7.3.8 (patch) / 8.4.4 |
| Editor | CodeMirror 6 via `@uiw/react-codemirror` | 4.25.5 | 4.25.14 |
| Ícones | lucide-react | 0.575.0 | 1.94.0 |
| E2E | Cypress | 15.11.0 | 15.21.2 / 16.6.0 |
| Lint | ESLint 9 + typescript-eslint 8 | 9.39.3 | 10.17.0 |
| Release | standard-version (projeto **descontinuado**) | 9.5.0 | — |
| Plugins Tauri JS | dialog 2.6 / fs 2.4.5 / http 2.5.7 / websocket 2.4.2 | | 2.9 / 2.8 / 2.10 / 2.5.1 |

Ambiente onde rodei: Node 22.23.4, cargo 1.100.

### Vulnerabilidades (`npm audit`)

- **Total (com dev):** 33 — 3 críticas, 15 altas, 13 moderadas, 2 baixas. Todas têm `npm audit fix` disponível.
  - As críticas/altas estão no **Vite 7.3.1** (path traversal, leitura arbitrária via WS do dev server, RCE com dev server exposto na rede), `launch-editor`, `zod` etc. Afetam o **ambiente de desenvolvimento**, não o binário.
- **Só produção (`--omit=dev`):** 2 — `js-yaml` 4.0–4.3.1 (alta) e `uuid` 13.0.0 (moderada). Ambas resolvem com bump de patch/minor.

### Rust (`src-tauri`)

- `cargo check` **não rodou** nesta máquina: falta a lib de sistema `webkit2gtk-4.1` (Fedora: `webkit2gtk4.1-devel`). Não é problema do código.
- `cargo audit` não está instalado — não foi possível auditar crates.
- `Cargo.toml` ainda com metadados do template: `name = "app"`, `version = "0.1.0"`, `authors = ["you"]`, `description = "A Tauri App"`, `license = ""` (fora de sincronia com 1.4.0).
- `rand 0.8` (atual é 0.9), `sha1 0.10`.

### Outros

- **Dois lockfiles** (`package-lock.json` e `yarn.lock`). O `npm install` reescreve o `yarn.lock` — fonte de diff espúrio. Escolher um.
- `spark-md5.d.ts` solto na raiz.

---

## 3. Arquitetura atual e problemas

### 3.1 Estrutura

```
src/
├── App.tsx                 2.132 linhas  ← ainda o "cérebro"
├── context/RequestContext.tsx   223
├── hooks/  useRequest (861), useCollection (495), useEnvironment (160), useWebSocket (113)
├── components/
│   ├── http/      CollectionTree, RequestBuilder, ResponseViewer, WebSocketPanel, ...
│   ├── layout/    Sidebar, SidebarModeSwitch
│   ├── devtools/  DevToolsPanel + tools/ (20 ferramentas)
│   └── ErrorBoundary/
├── utils/safeFetch.ts
├── types/index.ts
└── index.css (1.421) + styles/global.css (1.253) + styles/themes.css + App.css (479)
src-tauri/src/lib.rs        500 linhas (RTSP/ffmpeg, ONVIF SOAP, ping)
```

Houve uma refatoração parcial recente (commits `0ef3b3a`, `6b34834`): hooks e contexto foram extraídos, mas o `App.tsx` continua com **17 `useState`** e **277 estilos inline**. A documentação (`ARCHITECTURE.md`, `TASKS.md`, `CLAUDE.md`) está **desatualizada** — fala em monolito de ~3.940 linhas e versão 1.3.2.

### 3.2 Problemas encontrados

**Arquivos gigantes**
- `App.tsx` (2.132), `RtspCameraTool.tsx` (1.562), `LabelPrinterTool.tsx` (1.230), `useRequest.ts` (861), `NetworkTool.tsx` (609), `JWTTool.tsx` (598). Vários tools acima de 300 linhas misturando UI, parsing e estado.
- `lib.rs` com 500 linhas mistura ffmpeg, ONVIF, SOAP, data/hora caseira (`chrono_lite_now`) e ping num único arquivo.

**Duplicação**
- Funções definidas tanto em `App.tsx` quanto nos hooks/contexto: `exportCollection`, `getActiveNode`, `sendWsMessage` (indício de extração incompleta).
- Duas ferramentas JWT (`JWTDecoder.tsx` e `JWTTool.tsx`) e duas de rede (`NetworkTool.tsx` vs `IpInfoTool`/`DnsLookupTool`/`PingTool`) com sobreposição.
- CSS em 4 arquivos (~3.200 linhas) + estilos inline em massa (277 em `App.tsx`, 99 em `RtspCameraTool`, 86 em `LabelPrinterTool`). Sem convenção única.
- `@tauri-apps/plugin-dialog`/`plugin-fs` importados estática e dinamicamente ao mesmo tempo (aviso do Vite; anula o code-split).

**Tipagem fraca**
- Lint acusa **75 `any` explícitos** (17 só em `useRequest.ts`, 8 em `useWebSocket.ts`, 6 em `useCollection.ts`, 2 em `types/index.ts`). O próprio `CLAUDE.md` proíbe `any` sem justificativa.

**Qualidade / React**
- 10 variáveis não usadas, 4 `exhaustive-deps`, 4 `set-state-in-effect`, componentes criados durante render (7+5 avisos "renders"), `prefer-const`, `no-empty`.
- Bundle único de **1,4 MB** (412 KB gzip) — sem code-splitting; as DevTools poderiam ser lazy.

**Testes**
- Só E2E (Cypress, rodando no browser contra o Vite). **Nenhum teste unitário** — parsers (`labelPrinterParsers.ts`, CPF/CNPJ, cron, interpolação de variáveis, geração de snippets) são candidatos óbvios a Vitest.
- Nada testa o caminho Tauri (plugins http/fs/dialog, comandos Rust).
- 7 testes marcados `pending` (3 em `bug_fixes_phase1`, 4 em `websocket_ui`).
- CI (`deploy.yml`) só publica no GitHub Pages; **não roda lint, build de tipos nem testes** em PR.

**Segurança no Tauri**
- **CSP desativada** (`"csp": null` em `tauri.conf.json`). Com execução de scripts de usuário e renderização de HTML de respostas, isso é o ponto mais sensível. Definir CSP restritiva.
- **Capabilities amplas:** `http:default` liberado para `http://*` e `https://*` (aceitável para um cliente de API, mas deve ser documentado como decisão), `fs:default` + `allow-write-file`/`allow-read-file` sem `scope` de caminho explícito, escrita em Desktop/Documents/Downloads.
- **Scripts pré-requisição** rodam com `new AsyncFunction(...)` no contexto da própria WebView, com acesso a `fetch`, `tauriFetch` e, portanto, a todas as APIs Tauri expostas. Uma coleção importada maliciosa executa código com essas permissões. Considerar sandbox (Web Worker / iframe sem `__TAURI__`) e aviso ao importar coleções com scripts.
- **Comandos Rust:**
  - `ping_host` passa `host` direto como argumento do `ping` (sem shell, então não há injeção de comando, mas há **injeção de opções** se começar com `-`). Além disso usa `-n`/`-w` (flags do Windows) — **não funciona em Linux/macOS**.
  - `start_rtsp_stream` / `rtsp_snapshot` passam URL do usuário ao ffmpeg (mesmo cuidado: validar esquema `rtsp://`).
  - `find_ffmpeg` procura caminhos fixos do Windows (inclusive `ffmpeg-8.1-full_build`).
  - ONVIF envia credenciais WSSE; `state.0.lock().unwrap()` pode dar panic se o mutex envenenar.
- Janela com 1920×1080 fixo de tamanho inicial (pode estourar telas menores).

**Outros**
- `Cargo.toml` com metadados de template (ver seção 2).
- Interface em PT-BR, mas README e mensagens em inglês/português misturados.
- `README.md` tem emojis corrompidos (`�`).

---

## 4. Estado real: build, lint e testes

| Verificação | Resultado |
|---|---|
| `npm ci` | OK |
| `npm run build` (`tsc -b && vite build`) | **Passa**, com avisos: chunk de 1,4 MB; import estático+dinâmico de plugins Tauri |
| `npm run lint` | **Falha** — 117 problemas (109 erros, 8 avisos); 75 são `no-explicit-any` |
| `npx cypress run` (contra `vite` em :5173) | **Passa** — 147 testes: 140 passando, 0 falhando, 7 pendentes (4min24s) |
| `cargo check` (src-tauri) | **Não executado** — falta `webkit2gtk-4.1` no sistema |
| `npm audit` | 33 vulnerabilidades (2 em dependências de produção) |

Observação: `npm install` altera o `yarn.lock`; revertido após a análise.

---

## 5. Plano de refatoração (fases priorizadas)

Esforço em dias de trabalho de 1 dev (estimativa grosseira).

### Fase 0 — Higiene e rede de segurança (1–2 d) — **prioridade máxima**
- `npm audit fix` / bump de patches (Vite 7.3.8, js-yaml, uuid, plugins Tauri 2.x).
- Escolher um gerenciador (npm) e remover `yarn.lock`.
- Corrigir `Cargo.toml` (nome, versão, autor, licença); sincronizar versão via `.versionrc`.
- CI de PR: `lint` + `tsc` + `cypress run` (+ `cargo check`/`clippy`).
- Atualizar `docs/` para refletir o estado real.

### Fase 1 — Segurança Tauri (2–3 d)
- CSP restritiva em `tauri.conf.json`.
- `fs` com `scope` explícito; revisar se `fs:default` é necessário.
- Isolar execução de scripts (Worker sem acesso a `__TAURI__`) mantendo o contrato `aurafetch.setEnv/setVar/log`; aviso ao importar coleção com scripts.
- Validar entradas em `ping_host` (host sem `-`, flags por SO) e URLs RTSP; remover `unwrap()` de mutex.

### Fase 2 — Tipagem e lint zerado (2–3 d)
- Eliminar os 75 `any` (tipos em `types/` organizados por assunto).
- Corrigir os 34 problemas restantes de lint (hooks, unused, componentes em render).
- Lint passa a bloquear CI.

### Fase 3 — Desmontar o `App.tsx` e remover duplicação (4–6 d)
- Mover estado restante para contextos/hooks por domínio (`collection`, `request`, `environment`, `websocket`, `ui`).
- Remover as versões duplicadas de `exportCollection`, `getActiveNode`, `sendWsMessage`.
- `App.tsx` vira só composição de layout (meta: < 200 linhas).
- Unificar JWT (Decoder+Tool) e ferramentas de rede.

### Fase 4 — DevTools e backend Rust por assunto (3–5 d)
- Quebrar `RtspCameraTool`, `LabelPrinterTool`, `NetworkTool` em componentes + lógica pura (`*.service.ts`).
- `lib.rs` → módulos `rtsp.rs`, `onvif.rs`, `network.rs`, `commands.rs`; trocar `chrono_lite_now` por crate.
- Lazy-load das DevTools (`React.lazy`) para reduzir o bundle.

### Fase 5 — Estilos (2–4 d)
- Consolidar `index.css`/`global.css`/`App.css`/`themes.css` em CSS organizado por assunto (tokens, layout, componentes); retirar estilos inline.

### Fase 6 — Testes unitários (2–3 d, contínuo)
- Vitest para lógica pura: interpolação de variáveis, snippets, parsers de etiqueta, CPF/CNPJ, cron, auth inheritance.
- Reativar ou remover os 7 testes pendentes.

### Fase 7 — Upgrades maiores (opcional, 2–4 d)
- Vite 8, ESLint 10, lucide-react 1.x, Cypress 16, TypeScript 7; trocar `standard-version` (descontinuado) por `release-please` ou `commit-and-tag-version`.

**Total estimado:** ~18–30 dias, em PRs pequenos por fase, sempre com Cypress verde.

---

## 6. Proposta de `CLAUDE.md` atualizado

```markdown
# CLAUDE.md — AuraFetch

Cliente de API desktop (Tauri 2 + React 19 + TypeScript). Também roda como web app (GitHub Pages).

## 1. Modo de trabalho

- Uma tarefa por vez; confirmar a abordagem antes de codar.
- Mexer só no necessário; nada de refatoração fora do pedido.
- Perguntar antes de assumir.
- Nunca commitar sem o usuário pedir.
- Sem emojis em código ou respostas.
- Respostas curtas e diretas, em português.

## 2. Início de sessão

Ler `docs/PROJECT_OVERVIEW.md`, `docs/ARCHITECTURE.md`, `docs/TASKS.md`.

## 3. Convenções de código

### Organização por assunto
- Código agrupado por domínio, não por tipo técnico global:
  `src/features/<assunto>/` com `components/`, `hooks/`, `services/` (lógica pura), `types.ts`.
  Assuntos: `collection`, `request`, `environment`, `websocket`, `devtools/<ferramenta>`.
- Rust: um módulo por assunto (`rtsp.rs`, `onvif.rs`, `network.rs`); `lib.rs` só registra comandos e plugins.
- Um arquivo não passa de ~300 linhas; acima disso, dividir.

### Regions
- Blocos lógicos envoltos em regions:
  - TS/TSX: `// #region Nome` … `// #endregion`
  - CSS: `/* #region Nome */` … `/* #endregion */`
  - Rust: `// #region Nome` … `// #endregion`
- Ordem sugerida num componente: Imports, Tipos, Estado, Efeitos, Handlers, Render.

### Comentários
- Um comentário curto (1 linha) acima de cada função/bloco dizendo a utilidade, não o "como".
- Não comentar código não modificado.

### Formatação
- Indentação de 2 espaços (TS/CSS), 4 (Rust, `rustfmt`).
- Prettier + ESLint para TS; `cargo fmt` + `clippy` para Rust. Código entregue já formatado.
- Sem estilos inline; CSS por assunto em `src/styles/`.

### Tipagem
- Proibido `any` (lint bloqueia). Usar `unknown` + narrowing quando necessário.
- Tipos de dados ficam no `types.ts` do assunto. Sem classes de "model": apenas tipos/interfaces e funções.

### Back-end (Rust / comandos Tauri)
- Sem models/structs de domínio: comandos fazem a operação e devolvem o resultado (`Result<T, String>`).
- Validar toda entrada vinda do frontend (hosts, URLs, caminhos).
- Nada de `unwrap()` em código de comando.

## 4. Stack

Tauri 2 · React 19 · TypeScript 5.9 · Vite 7 · CodeMirror 6 · Lucide · Cypress 15 · Vitest (unitários).
Gerenciador de pacotes: **npm** (apenas `package-lock.json`).

## 5. Persistência

| Dado | Chave localStorage |
|---|---|
| Coleções | `aurafetch_collection_v2` |
| Variáveis globais | `aurafetch_globals` |
| Environments | `aurafetch_envs` |
| Environment ativo | `aurafetch_env_active` |

Nunca salvar binários/imagens no localStorage.

## 6. Regras de UI

- Interface em português brasileiro.
- Body type labels: `type.toUpperCase()`.
- Toda API Tauri atrás de `isTauri()` com fallback para browser.
- Contrato de scripts imutável: `aurafetch.setEnv()`, `aurafetch.setVar()`, `aurafetch.log()`.

## 7. Segurança

- CSP sempre ativa em `tauri.conf.json`.
- Capabilities mínimas; `fs` sempre com `scope`.
- Scripts de usuário rodam isolados, sem acesso a `__TAURI__`.

## 8. Testes

- Lógica pura: Vitest (`*.test.ts` ao lado do arquivo).
- Fluxos de UI: Cypress. Em elementos dentro de `overflow: hidden`, usar `.should('exist')`.
- Antes de declarar concluído: `npm run lint`, `npm run build`, `npm run test`, `npm run cypress:run`.

## 9. Comandos

npm run dev · npx tauri dev · npm run build · npx tauri build · npm run lint ·
npm run test · npm run cypress:run · npm run release[:minor|:major]

## 10. Release

1. `npm run release` — bump, CHANGELOG, tag (sincroniza `tauri.conf.json` e `Cargo.toml`)
2. `git push --follow-tags origin main`
3. `npx tauri build`
4. `gh release create vX.Y.Z` com instaladores
5. Atualizar `docs/PROJECT_OVERVIEW.md` e `docs/TASKS.md`
```
