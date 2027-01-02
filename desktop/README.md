# AuraFetch desktop

Caixa de ferramentas de desenvolvimento em um app desktop nativo, feito em
[Aylis](https://aylis.dev) + Rust. É a reescrita do AuraFetch React/Tauri que está na raiz do
repositório (que continua lá, sem mudanças).

## Ferramentas

| Categoria (atalho) | Ferramentas |
|---|---|
| **Diagram** (Ctrl+1) | Mapa do projeto: pastas, arquivos e dependências em grafo |
| **Ingest** (Ctrl+2) | Junta o projeto num texto para LLM (árvore, arquivos, tokens) e gera o `RESUMO.md` |
| **RTSP** (Ctrl+3) | Testa câmeras IP (OPTIONS/DESCRIBE, codecs), vídeo ao vivo, foto/MJPEG por HTTP, PTZ ONVIF (sem ONVIF, o painel diz que a câmera não expõe PTZ), câmeras salvas (senha opcional no chaveiro do sistema) |
| **Rede** (Ctrl+4) | Ping, teste de porta TCP, DNS (A, AAAA, CNAME, MX, TXT, NS, SOA por DoH; nomes locais pelo sistema), meu IP público |
| **Texto e dados** (Ctrl+5) | Codificar (Base64, Hex, URL), Hash, JSON↔YAML, Diff, Regex |
| **Geradores** (Ctrl+6) | UUID, Senha, Códigos (QR, EAN-13/8, UPC-A, Code 39/128) |
| **Validação** (Ctrl+7) | Documentos (CPF/CNPJ…), JWT (ler e assinar), Cron |
| **Etiquetas** (Ctrl+8) | Editor ZPL/DPL com prévia, conversão entre as linguagens, Labelary e impressão |
| **HTTP** (Ctrl+9) | Cliente de API: coleções (workspace › pasta › requisição), ambientes e globais, auth herdada da pasta, JSON/form/multipart/binário/GraphQL, WebSocket, histórico, console, cURL ↔ requisição, snippet (cURL, fetch, Python), importar AuraFetch/React e Postman v2, Runner declarativo (passos, extrações e asserções), "Virar teste" (a resposta vira um caso de teste) |
| **Testes de API** (Ctrl+T) | Suítes em YAML versionáveis: asserções (status, tempo, headers, corpo, JSONPath, JSON Schema, snapshot), ambientes com segredos no chaveiro, preparo/limpeza, relatórios HTML e JUnit, histórico, importar OpenAPI/Postman/curl e linha de comando (`aura_fetch testar`). Guia: [docs/testes-api.md](docs/testes-api.md) |

Ctrl+Shift+L alterna o tema claro/escuro.

### Testes de API no terminal

```bash
aura_fetch testar testes-api/ --ambiente dev --junit relatorio.xml
```

Sai com `0` quando tudo passa, `1` quando algo falha e `2` quando o comando ou a suíte estão errados. O guia completo, com o formato da suíte, está em [docs/testes-api.md](docs/testes-api.md), e o exemplo que roda contra a API do manejo-animais em [docs/exemplos/testes-api/](docs/exemplos/testes-api/).

### HTTP: dados e Runner

- A coleção fica em `$XDG_DATA_HOME/aurafetch/workspace.json` (ou `~/.local/share/...`), com
  permissão 0600, no mesmo formato do AuraFetch React (importa e exporta sem conversão).
  `AURAFETCH_DADOS=<pasta>` usa outra pasta. Importar junta workspaces; nada é apagado.
- Métodos: GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS e WS. Exportar pede confirmação para
  substituir e grava só para o dono (0600), porque o arquivo pode ter tokens e senhas.
- Variáveis `{{x}}`: como no Postman, o ambiente ativo vence as variáveis das pastas (da mais
  funda para a raiz), que vencem as globais. `usuário:senha@` na URL vira auth Basic.
- Variável secreta: escreva `!senha = valor` no editor. O valor vai para o chaveiro do sistema
  (no arquivo fica só `🔒 no chaveiro do sistema`) e sai vazio no export, como as senhas e
  tokens da auth. Coleções do Postman com `"type": "secret"` entram já como secretas.
- **Runner** (aba Runner da pasta ou do workspace): roda as requisições de dentro como passos,
  na ordem, sem executar código. Uma instrução por linha:

  ```text
  repetir 2              # 1 a 1000 vezes
  intervalo 500ms        # espera entre passos (ms ou s, até 600 s)
  parar na falha         # ou: continuar
  definir usuario = admin -> ambiente

  passo Login            # nome da requisição (ou "Pasta / Nome" se repetir)
    token = json $.token -> ambiente      # json <caminho>, header <nome> ou status
    id = json data.items[0].id -> global  # -> ambiente | global | pasta
    espera status = 200                   # =, !=, <
    espera json $.nome contém Ana         # =, !=, contém, <, existe
    espera header Content-Type contém json
    espera tempo < 800ms
  ```

  Também valem `espera corpo contém texto`, `passo Login [2]` (a 2ª requisição com esse nome)
  e `# comentário` no fim da linha do passo. `$..` (descida recursiva) não é suportado. Um 4xx
  ou 5xx sem `espera status` conta como falha (escreva `espera status = 404` se for o
  esperado), e `existe` passa mesmo com valor null.
  As variáveis extraídas valem nos passos seguintes e ficam gravadas no fim. O relatório mostra
  cada passo (status, tempo, ✔/✖ de cada asserção, variáveis) e é exportado em JSON (0600).
  Sem ambiente ativo, "-> ambiente" grava nas Globais (o relatório diz onde ficou).
  O botão Parar solta na hora até um passo lento (a resposta é ignorada), e o resumo diz
  "■ Parado em <passo> (passo interrompido)".
- GraphQL: a query e as variáveis ficam lado a lado, e as variáveis precisam ser um objeto JSON.
  `ws://` com método HTTP pede para escolher WS.
- Memória: acima de 1 MB, só as 2 respostas mais novas guardam o corpo. As mais antigas mostram
  um aviso com "Enviar de novo".
- Scripts antigos (setupScript do React, eventos do Postman) não rodam mais: a importação
  guarda o texto sem executar e converte os casos simples (`pm.environment.set("x",
  pm.response.json().token)`, `pm.expect(pm.response.code).to.equal(200)`,
  `pm.response.to.have.status(201)`, `to.include`, `responseTime` e afins) em passos do Runner.
  O que não converte fica comentado no Runner, e o aviso diz que o script precisa ser refeito.
  A pasta convertida fica marcada (`scriptsConvertidos`): exportar e reimportar não converte de
  novo nem duplica passos.

## Instalar (Fedora, RPM)

O pacote é RPM, porque o alvo é o Fedora e o RPM declara as dependências do GStreamer (o
AppImage não teria como). O `aylis-tool publish --target linux --installer` só gera `.deb`.
Para gerar o RPM, sem sudo:

```bash
cd desktop
empacotamento/linux/gerar-rpm.sh
```

Ele sai em `empacotamento/linux/saida/aurafetch-<versão>-1.fc<NN>.x86_64.rpm` e instala o
binário `aurafetch`, o atalho do menu (`aurafetch.desktop`), o ícone, a LICENSE (MIT) e o NOTICE. Para
instalar (esses comandos são seus, com sudo):

```bash
sudo dnf install ./empacotamento/linux/saida/aurafetch-1.0.0-1.fc45.x86_64.rpm
```

No Windows, o instalador `.msi` (o aplicativo e o `aura_fetch_cli` para o terminal) sai com:

```powershell
powershell -ExecutionPolicy Bypass -File empacotamento\windows\gerar-instalador.ps1 -Saida C:\saida
```

Precisa do pacote WiX (`aylis-tool packages install wix`) e do projeto confiado no Aylis. Sem certificado,
o Windows mostra "editor desconhecido" ao instalar.

```bash
sudo dnf install gstreamer1-plugin-libav
```

### Vídeo ao vivo: GStreamer e H.265

O RTSP e o MJPEG tocam pelo GStreamer. O RPM pede `gstreamer1-plugins-base` e
`gstreamer1-plugins-good`, e recomenda `gstreamer1-plugin-libav`: sem o libav não há
decodificador de **H.265**, o formato da maioria das câmeras (a Yoosee manda H.265 1920×2160).
Sem ele, o Ver ao vivo diz qual pacote falta, em vez de ficar na tela preta.

**Quadro perdido não deixa a tela cinza.** O vídeo H.265 passa pela ponte local
(`modulos/rtsp/ponte.rs`), que descarta o quadro que chegou pela metade e renumera os seguintes
para se apoiarem na última imagem boa (`emenda.rs`, `emenda_rtp.rs`). Vale para a Yoosee sem
DESCRIBE e para a câmera comum, que abre pelo caminho padrão (`padrao.rs`); se ela não entregar
por TCP, o player vai direto. A ideia e parte do código vêm do
[myopsee](https://github.com/e-rust/myopsee) (MIT, veja o `NOTICE`). Para conferir na câmera:
`docs/h265-roteiro-ao-vivo.md`.

### Detecção de objetos (local)

A aba **Detecção** do RTSP marca pessoas, veículos e animais no vídeo ao vivo, com zonas de
alerta e um histórico com miniaturas. Tudo roda neste computador: nenhum quadro sai da
máquina. A câmera dupla (1920×2160, duas lentes empilhadas) é analisada lente por lente.

- **Modelo:** YOLOX-tiny (Megvii), licença **Apache-2.0**, entrada 416×416, 80 classes COCO.
  Não usamos YOLOv5/v8 (AGPL). O arquivo não vem no RPM nem no repositório.
- **Motor:** ONNX Runtime do sistema, na CPU, carregado em tempo de execução (o build não baixa
  nada). Outra cópia da biblioteca: `AURAFETCH_ONNXRUNTIME=/caminho/libonnxruntime.so`.
- **Dados:** zonas, eventos e miniaturas ficam em `<pasta de dados>/deteccao/`
  (`AURAFETCH_DADOS` muda a pasta). O histórico se limpa sozinho: 30 dias ou 100 MB.

Para ligar (esses comandos são seus):

```bash
sudo dnf install onnxruntime
```

```bash
mkdir -p ~/.local/share/aurafetch/modelos && curl -L -o ~/.local/share/aurafetch/modelos/yolox_tiny.onnx https://github.com/Megvii-BaseDetection/YOLOX/releases/download/0.1.1rc0/yolox_tiny.onnx
```

```bash
sha256sum ~/.local/share/aurafetch/modelos/yolox_tiny.onnx
```

No Windows (PowerShell), ponha a `onnxruntime.dll` do pacote `onnxruntime-win-x64` (1.24 ou mais
nova, de github.com/microsoft/onnxruntime/releases) em `%APPDATA%\aurafetch\bibliotecas` e baixe o modelo:

```powershell
New-Item -ItemType Directory -Force "$env:APPDATA\aurafetch\modelos"; Invoke-WebRequest "https://github.com/Megvii-BaseDetection/YOLOX/releases/download/0.1.1rc0/yolox_tiny.onnx" -OutFile "$env:APPDATA\aurafetch\modelos\yolox_tiny.onnx"
```

```powershell
Get-FileHash "$env:APPDATA\aurafetch\modelos\yolox_tiny.onnx"
```

O vídeo ao vivo no Windows usa o GStreamer (instalador MSVC de 64 bits, completo, de
gstreamer.freedesktop.org/download).

O resultado tem de ser `427cc366d34e27ff7a03e2899b5e3671425c262ea2291f88bb942bc1cc70b0f7`
(20.219.662 bytes). O app confere o SHA-256 antes de abrir o modelo e recusa outro arquivo
(valor fixo em `rust/src/modulos/deteccao/modelo.rs`).

Desempenho medido (CPU de 12 núcleos, 4 threads de inferência): 25 ms por quadro 1080p e
49 ms na câmera dupla (duas lentes), cerca de 4 núcleos ocupados enquanto a detecção roda.
O roteiro para conferir com a câmera de verdade está em `docs/deteccao-roteiro-ao-vivo.md`.

## Dependências para compilar (Fedora)

```bash
sudo dnf install rust cargo gcc pkgconf-pkg-config alsa-lib-devel dbus-devel fontconfig-devel
```

```bash
sudo dnf install gstreamer1-devel gstreamer1-plugins-base gstreamer1-plugins-good gstreamer1-plugin-libav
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

Para escolher o backend: `AURAFETCH_BACKEND=x11` ou `AURAFETCH_BACKEND=wayland` (este não cai
para o X11). Um valor que não existe é avisado no log, e o app segue no automático.

O modo QA só existe compilado com `--features qa` (o RPM e o `--release` comum não têm). Nele,
`AURAFETCH_QA_TOKEN` liga o MCP de teste, e o HTTP mostra o campo "QA: caminho…": preenchido, ele faz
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
- `tests/rtsp_emenda.rs` — câmera falsa com H.265 de verdade e quadros perdidos: a tela não
  fica cinza (com `servir`, a mesma câmera fica no ar para o QA).
- `tests/http*.rs` — HTTP de ponta a ponta contra servidores locais: envio, ambiente e pasta,
  cURL/código/importar/exportar, WebSocket, wss e GraphQL, Runner (`http_runner.rs`).

Os relatórios de QA ficam em `docs/qa/` (fora do Git); o histórico resumido está em
`docs/qa/RESUMO.md`.

## Limites conhecidos

- **Senha da câmera no pipeline (B2):** numa câmera H.264 que aceita o DESCRIBE (ou H.265 só por
  UDP), a URL com a senha vai
  no texto do pipeline do GStreamer, que o `aylis-media` monta. Com `GST_DEBUG` ligado, o log
  do GStreamer mostra a senha; o AuraFetch avisa no próprio log quando isso acontece. A ponte
  (H.265) não leva senha: o player só vê `127.0.0.1` com um caminho aleatório.
- **Renderização por CPU no Linux (B4):** o projeto usa `render.linux = cpu` porque a GPU
  travava em `eglSwapBuffers` no Wayland. Custa CPU em janelas grandes e no vídeo; a GPU no X11
  ainda precisa ser reavaliada antes de trocar.
- **Cancelar (ureq 2):** o Cancelar corta o download do corpo no próximo pedaço de 64 KB, mas
  não interrompe a conexão ou o TLS no meio; esses respeitam o prazo de conexão (10 s).
- **Fora do git (B7):** `AuraFetch.aylisproj` muda pela IDE e `docs/qa/` são relatórios das
  rodadas de QA; ficam fora dos commits do código de propósito.

## Organização

Por assunto (veja `CLAUDE.md`): `forms/<assunto>/` e `rust/src/forms/<assunto>/` (tela),
`rust/src/modulos/<assunto>/` (lógica sem tela) e `rust/src/compartilhado/` (o que várias
ferramentas usam). `rust/generated/` é gerado pelo `aylis-tool` e não se edita.
