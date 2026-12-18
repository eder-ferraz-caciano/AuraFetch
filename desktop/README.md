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

Ctrl+Shift+L alterna o tema claro/escuro.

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

Os relatórios de QA ficam em `docs/qa/` (fora do Git); o histórico resumido está em
`docs/qa/RESUMO.md`.

## Organização

Por assunto (veja `CLAUDE.md`): `forms/<assunto>/` e `rust/src/forms/<assunto>/` (tela),
`rust/src/modulos/<assunto>/` (lógica sem tela) e `rust/src/compartilhado/` (o que várias
ferramentas usam). `rust/generated/` é gerado pelo `aylis-tool` e não se edita.
