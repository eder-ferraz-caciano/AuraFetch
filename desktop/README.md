# AuraFetch desktop

Caixa de ferramentas de desenvolvimento em um app desktop nativo, feito em
[Aylis](https://aylis.dev) + Rust. É a reescrita do AuraFetch React/Tauri que está na raiz do
repositório (que continua lá, sem mudanças).

## Ferramentas

| Categoria (atalho) | Ferramentas |
|---|---|
| **Diagram** (Ctrl+1) | Mapa do projeto: pastas, arquivos e dependências em grafo |
| **Ingest** (Ctrl+2) | Junta o projeto num texto para LLM (árvore, arquivos, tokens) e gera o `RESUMO.md` |
| **RTSP** (Ctrl+3) | Testa câmeras IP (OPTIONS/DESCRIBE, codecs), vídeo ao vivo, foto/MJPEG por HTTP, PTZ ONVIF e Yoosee, câmeras salvas (senha opcional no chaveiro do sistema) |
| **Rede** (Ctrl+4) | Ping, teste de porta TCP, DNS (A, AAAA, CNAME, MX, TXT, NS, SOA por DoH; nomes locais pelo sistema), meu IP público |
| **Texto e dados** (Ctrl+5) | Codificar (Base64, Hex, URL), Hash, JSON↔YAML, Diff, Regex |
| **Geradores** (Ctrl+6) | UUID, Senha, Códigos (QR, EAN-13/8, UPC-A, Code 39/128) |
| **Validação** (Ctrl+7) | Documentos (CPF/CNPJ…), JWT (ler e assinar), Cron |
| **Etiquetas** (Ctrl+8) | Editor ZPL/DPL com prévia, conversão entre as linguagens, Labelary e impressão |
| **HTTP** (Ctrl+9) | Cliente de API: coleções (workspace › pasta › requisição), ambientes e globais, auth herdada da pasta, JSON/form/multipart/binário/GraphQL, WebSocket, histórico, console, cURL ↔ requisição, snippet (cURL, fetch, Python), importar AuraFetch/React e Postman v2, scripts de pasta em JavaScript |

Ctrl+Shift+L alterna o tema claro/escuro.

### HTTP: dados e scripts

- A coleção fica em `$XDG_DATA_HOME/aurafetch/workspace.json` (ou `~/.local/share/...`), com
  permissão 0600, no mesmo formato do AuraFetch React (importa e exporta sem conversão).
  `AURAFETCH_DADOS=<pasta>` usa outra pasta. Importar junta workspaces; nada é apagado.
- Métodos: GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS e WS. Exportar pede confirmação para
  substituir e grava só para o dono (0600), porque o arquivo pode ter tokens e senhas.
- Variáveis `{{x}}`: como no Postman, o ambiente ativo vence as variáveis das pastas (da mais
  funda para a raiz), que vencem as globais. `usuário:senha@` na URL vira auth Basic.
- Os scripts de pasta rodam no motor boa_engine num processo filho (o próprio executável com
  `AURAFETCH_SCRIPT=1`), sem variáveis de ambiente do app, sem arquivo nem processo, com
  512 MB de memória, 10 s de CPU e 60 s de relógio. A rede é só `fetch`/`pm.sendRequest`, que
  passam pelo mesmo envio das requisições (prazo de 30 s). APIs: `aurafetch.setEnv/getEnv/
  setVar/getVar/setGlobal/getGlobal/log/test/expect`, `pm.environment/globals/variables/
  collectionVariables/test/expect/sendRequest` e `console.*`. Erros em português.

## Dependências (Fedora)

```bash
sudo dnf install rust cargo gcc pkgconf-pkg-config alsa-lib-devel dbus-devel fontconfig-devel
```

- `alsa-lib-devel`: o som do vídeo ao vivo.
- `dbus-devel`: o chaveiro do sistema (Secret Service), usado por "Lembrar senha" no RTSP.
  Em execução, um chaveiro ativo (GNOME Chaves ou KWallet); sem ele, o app avisa e a senha
  fica sem ser lembrada.
- `aylis-tool` (a CLI do Aylis 0.26) no `PATH`, para gerar o código dos forms e conferir o projeto.

## Compilar e rodar

```bash
cd desktop
aylis-tool generate AuraFetch.aylisproj
aylis-tool check AuraFetch.aylisproj
aylis-tool build AuraFetch.aylisproj
```

Ou direto com o Cargo, na pasta `desktop/rust`:

```bash
cargo run --release
```

O binário sai em `~/.cache/aylis/target/release/aura_fetch` (o Aylis usa um alvo comum).

No Wayland, se o compositor não abrir a janela em 5 s (por exemplo, com a tela apagada), o app
registra no log e se reabre pelo X11 (Xwayland). A primeira linha do log diz o backend usado.

No modo QA (`AURAFETCH_QA_TOKEN`), o HTTP mostra o campo "QA: caminho…": preenchido, ele faz
Importar e Exportar usarem esse caminho em vez do diálogo nativo, que o MCP não alcança.

## Testar

```bash
cd desktop/rust && cargo test
```

- `src/**` — testes de unidade de cada módulo (parsers, conversões, validações).
- `tests/telas.rs`, `navegacao.rs`, `senders.rs` — cada ferramenta monta e cada atalho navega.
- `tests/layout.rs` — em 760×640, 1024×700 e 1440×900, nenhum controle fica estreito, baixo
  ou coberto por um irmão.
- `tests/sem_panico.rs` — fuzz com entradas hostis (controle, bidi, emoji, 120 mil
  caracteres) em todas as funções de entrada: nada entra em pânico e nenhuma mensagem de erro
  mostra caractere invisível cru.
- `tests/apos_erro.rs`, `etiquetas.rs`, `fotos.rs` — fluxos de tela de ponta a ponta (sem janela).
- `tests/http*.rs` — HTTP de ponta a ponta contra servidores locais: envio, ambiente e pasta,
  cURL/código/importar/exportar, WebSocket e GraphQL, script de pasta.
- `tests/script_processo.rs` — limites do processo do script (laço infinito, memória).

Os relatórios de QA ficam em `docs/qa/` (fora do Git); o histórico resumido está em
`docs/qa/RESUMO.md`.

## Organização

Por assunto (veja `CLAUDE.md`): `forms/<assunto>/` e `rust/src/forms/<assunto>/` (tela),
`rust/src/modulos/<assunto>/` (lógica sem tela) e `rust/src/compartilhado/` (o que várias
ferramentas usam). `rust/generated/` é gerado pelo `aylis-tool` e não se edita.
