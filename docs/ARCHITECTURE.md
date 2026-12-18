# AuraFetch — Architecture

> **Este documento é lido no início de cada sessão de desenvolvimento com IA.**
> Última atualização: 2026-12-18 | Versão: 1.4.0 (refatoração web)

---

## Estrutura de diretórios

O front é **modular por assunto** (`src/modulos/<assunto>`), com componentes globais em `src/componentes` e utilitários em `src/compartilhado`. Cada componente tem o seu `.css` ao lado, com uma classe semântica por elemento.

```
src/
├── main.tsx                     # ErrorBoundary + ProvedorHttp envolvem <App/>
├── App.tsx                      # Layout: Sidebar + área principal do modo (HTTP | Dev Tools)
├── styles/                      # themes.css (variáveis), global.css (classes base), animations.css
├── componentes/                 # Globais: Modal, Abas, TabelaChaveValor, EditorCodigo, Console, EstadoVazio, ErrorBoundary
├── compartilhado/               # base64, rede (safeFetch, isTauri, leitura de arquivo), salvarArquivo, erro
└── modulos/
    ├── layout/Sidebar.tsx       # Alternador HTTP Client | Dev Tools
    ├── devtools/                # Painel e ferramentas (QR, JWT, RTSP, etiquetas...)
    └── http/
        ├── http.tipos.ts        # Tipos do domínio (RequestModel, CollectionNode, ResultadoTeste...)
        ├── http.estado.tsx      # ProvedorHttp / useHttp: coleção, globais, nó ativo, resposta, logs, timeout
        ├── HttpTela.tsx         # Escolhe a tela pelo tipo do nó: BoasVindas, Workspace, Pasta, Requisição
        ├── colecao/             # Árvore (funções puras), fábricas, persistência, import Postman, sidebar
        ├── ambiente/            # Resolução de {{variáveis}} (pasta > ambiente > global) e CRUD de ambientes
        ├── auth/                # Editor de autenticação (inherit, bearer, basic, apikey, oauth2)
        ├── requisicao/          # Barra de URL, corpo, testes, snippet, montar/enviar requisição
        ├── resposta/            # Painel de resposta, visualizador (JSON, imagem, PDF, HTML isolado), testes
        ├── script/              # Scripts em Web Worker (API aurafetch.* + compat pm.*)
        ├── runner/              # Executa pasta/workspace em lote com relatório
        ├── websocket/           # Conexão (plugin Tauri ou WebSocket nativo) e chat
        ├── historico/           # Lista de histórico do workspace
        └── pasta/, workspace/   # Telas de configuração
src-tauri/src/lib.rs             # Comandos: RTSP (ffmpeg), PTZ/ONVIF, ping (validado, multiplataforma)
```

## Fluxo de uma requisição

1. `useExecucao.executar(noId, sinal)` lê o estado atual (`lerEstado()`).
2. `montarRequisicao` resolve variáveis, auth e headers herdados, path params e query → `{ metodo, url, headers, corpo }`.
3. `enviarRequisicao` usa `safeFetch` (plugin HTTP do Tauri ou `fetch` do navegador), com timeout e cancelamento.
4. `lerResposta` classifica o corpo (json, texto, imagem, pdf, html, binário) e mede tempo e tamanho.
5. Se houver `testScript`, roda no worker com `aurafetch.response`; resultados vão para `resposta.tests`.
6. Grava no histórico do workspace (máx. 50).

Funções puras (`arvore`, `variaveis`, `montarRequisicao`, `sincronizarUrl`, `snippets`, `script.api`, `importarPostman`, `enviarRequisicao`, `runner`) têm testes Vitest ao lado (`*.test.ts`).

## Scripts e testes

- Rodam num **Web Worker** (`script.worker.ts`), sem acesso ao DOM nem às APIs do Tauri; `fetch` é repassado ao app principal; limite de 30 s.
- Contrato estável: `aurafetch.setEnv`, `aurafetch.setVar`, `aurafetch.getVar`, `aurafetch.log`.
- Testes: `aurafetch.test(nome, fn)`, `aurafetch.expect(v)` (toBe, toEqual, toContain, toHaveProperty, toBeTruthy, `.not`...), `aurafetch.response` (status, headers, json(), text()).
- Compatibilidade Postman: `pm.test`, `pm.expect` (estilo chai), `pm.response.to.have.status/header`, `pm.environment`, `pm.variables`, `pm.globals`.

## Segurança

- Resposta HTML é exibida em `<iframe sandbox="">` (sem scripts, sem acesso ao app).
- CSP definida em `tauri.conf.json`.
- `ping_host` valida o host (sem opções injetadas) e usa flags por sistema; RTSP só aceita `rtsp://`/`rtsps://`.

## Persistência

| Dado | Chave localStorage | Formato |
|------|-------------------|---------|
| Coleções (principal) | `aurafetch_collection_v2` | JSON: array de `CollectionNode` (ambientes e histórico dentro do workspace) |
| Variáveis globais | `aurafetch_globals` | JSON: array de `EnvVar` |
| Legado | `aurafetch_envs`, `aurafetch_env_active` | Migrados na primeira leitura |

Gravação com debounce de 300 ms; arquivos (`webFile`, `webBinaryFile`) nunca vão para o localStorage.

## Padrões de teste

- **Vitest** (`npm test`) para funções puras.
- **Cypress** (`npm run cypress:run`, com `npm run dev` rodando): `cy.intercept()` para respostas, `cy.task()` para arquivos grandes, `selectFile()` para upload; `.should('exist')` em vez de `be.visible` dentro de `overflow: hidden`.
- CI (`.github/workflows/ci.yml`): typecheck, lint, prettier, vitest, build, Cypress e `cargo fmt/clippy/test`.
