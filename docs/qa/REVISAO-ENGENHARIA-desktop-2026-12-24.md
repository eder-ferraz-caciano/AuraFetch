# Revisão de engenharia — AuraFetch desktop (Aylis 0.26 + Rust)

Data: 2026-12-24 · Branch `feat/desktop-aylis` (HEAD `b5272d4`) · Revisão só de leitura.

Verificações executadas:
- `aylis-tool check AuraFetch.aylisproj`: 0 erros e 0 avisos.
- `cargo test --no-fail-fast`: 146 testes de módulo e 24 arquivos de integração passaram. **`tests/http_runner.rs` é instável:** falhou 2 de 4 vezes em `http_runner.rs:332`.
- Estado do git: `desktop/AuraFetch.aylisproj` está modificado sem commit; `ANALISE.md` e `docs/qa/` não estão versionados.

Este relatório fica em `docs/qa/` porque `desktop/docs/qa` não existe.

---

## 1. Achados por severidade

### CRÍTICO
Nenhum achado que derrube o app ou corrompa dados.
- Os `unwrap`/`expect` de produção são só os de regex constantes e o do provedor aws-lc (`compartilhado/tls.rs:35`). Todos são invariantes.

### ALTO

**A1. O contador `SESSOES_NA_CAMERA` sai de sincronia quando a escrita para o player falha depois do PLAY.**
- Onde: `modulos/rtsp/ponte.rs:322-324` (o `return` dentro do laço de `atender`).
- Cenário:
  - A ponte já está em PLAY (`camera = Some`, contador +1).
  - Chega um GET_PARAMETER ou outro pedido, e a escrita da resposta falha porque o player fechou a conexão.
  - O `return` pula o bloco das linhas 327-330: sem TEARDOWN e sem `fetch_sub`.
- Efeito:
  - O contador fica >0 para sempre. Todo "Ver ao vivo" seguinte espera os 3 s de `ponte.rs:178-181`.
  - A câmera segura a sessão por até 60 s e recusa a próxima. É o mesmo sintoma que o commit `b5272d4` quis corrigir.
- Correção:
  - Trocar os `return` das linhas 299 e 323 por `break`, para que o encerramento sempre rode.
  - Melhor ainda: um guarda RAII (`struct SessaoCamera` com `Drop`) que faz TEARDOWN e `fetch_sub`.

**A2. Um segundo PLAY na mesma conexão vaza a sessão da câmera e soma o contador duas vezes.**
- Onde: `ponte.rs:285-306`.
- Cenário:
  - O player manda PLAY de novo (pausa/retomar, reconexão do `rtspsrc`).
  - `abrir_com_tentativas` abre outra sessão na câmera. `camera = Some(...)` solta a anterior sem TEARDOWN, e o contador vai a 2.
  - No fim, só 1 é descontado.
- Efeito: o mesmo de A1, e a Yoosee (uma sessão por vez) recusa o novo PLAY com 502.
- Correção: se `camera.is_some()`, responder 200 sem reabrir, ou encerrar a sessão anterior e descontar antes de abrir outra.

**A3. Senhas e tokens do cliente HTTP ficam em texto puro no disco.**
- Onde:
  - `modulos/http/modelo.rs:42-60` (`access_token`, `token`, `password`);
  - gravados por `modulos/http/armazenamento.rs:83` em `~/.local/share/aurafetch/workspace.json`.
- Cenário: o arquivo tem permissão 0600, mas entra em backup e sincronização de nuvem. Ao exportar a coleção, os segredos vão junto.
- Efeito: contraria o requisito "senhas no chaveiro, nunca em texto puro". O RTSP cumpre esse requisito (`modulos/rtsp/chaveiro.rs`); o HTTP não.
- Correção:
  - Guardar no chaveiro os campos secretos de auth e as variáveis marcadas como secretas, com chave = id da requisição + campo.
  - No JSON, gravar só uma referência.
  - No export, perguntar se os segredos vão junto (padrão: não).

**A4. Não há empacotamento nem instalação.**
- O repositório não tem `.desktop`, ícone instalado (hicolor), RPM `.spec`, Flatpak, AppImage nem LICENSE do projeto. Só existe a licença da fonte Liberation Mono.
- O usuário final hoje só consegue compilar com `cargo`. Ver o checklist da seção 3.

### MÉDIO

**M1. O teste instável `tests/http_runner.rs:332` depende de tempo.**
- Ele espera "Rodando…" depois de um `advance(0.3)` fixo e falhou 2 de 4 vezes.
- Correção: esperar a condição em laço com teto, em vez de um tempo fixo.

**M2. O MCP de QA vai compilado no binário de release.**
- Onde: feature `mcp` sempre ligada em `Cargo.toml` e ativação em `forms/principal.rs:70-80`.
- O que está certo:
  - Ele escuta só em 127.0.0.1 (aylis-remote).
  - Exige token Bearer (`token_env`); com a variável vazia, não liga.
- O risco: qualquer processo que defina `AURAFETCH_QA_TOKEN` no ambiente do usuário ganha controle total da UI (`expose_ui: true`), inclusive de senhas lidas do chaveiro e mostradas no campo.
- Correção: tirar `mcp` das features padrão e ligá-lo por uma feature `qa`, com `#[cfg(feature = "qa")]` no `frmPrincipal_show`; o pacote de release sai sem ela.

**M3. O callback do "Ver ao vivo" não confere se o usuário parou nesse meio-tempo.**
- Onde: `forms/rtsp/rtsp.rs:200-214`.
- Cenário:
  - A sondagem e o `Ponte::iniciar` rodam em background e podem levar de 5 a 10 s.
  - Se o usuário clicar Parar ou trocar de câmera antes, o resultado chega, grava `data.ponte` e chama `tocar` assim mesmo.
- Correção: usar um contador de geração, como o `geracao` do HTTP (`forms/http/http.rs:1177`), e descartar resultados antigos.

**M4. A ponte local não tem autenticação.**
- Onde: `ponte.rs:182-208`.
- Ela escuta só em 127.0.0.1 numa porta efêmera nova a cada início, então não há reuso de porta. O ouvinte fecha em até 50 ms depois do `Drop`.
- O risco: qualquer processo local que acerte a porta recebe o vídeo, com a sessão aberta pelas credenciais do app. A ponte também atende vários clientes, e cada um faz o seu PLAY.
- Correção:
  - Colocar um caminho aleatório na URL (`rtsp://127.0.0.1:p/<nonce>`) e recusar pedidos sem ele.
  - Aceitar um único cliente por ponte.

**M5. Cancelar no HTTP e Parar no Runner não abortam a requisição em voo.**
- É a limitação conhecida do ureq 2.
- A resposta é descartada pelo `geracao`, mas a thread e o socket ficam vivos até o timeout (`envio.rs:41`).
- Com o Runner a `repetir 1000` e Parar/Rodar repetidos, threads se acumulam até o prazo vencer.
- Correção:
  - Limitar a uma thread órfã por vez.
  - Ou migrar para o ureq 3 / um cliente com socket próprio que receba `shutdown()` ao cancelar (o WebSocket já faz isso).

**M6. Dependências de execução do vídeo não estão documentadas no Fedora.**
- O `aylis-media` abre o GStreamer por `dlopen` (`libgstreamer-1.0.so.0`, `gst.rs:73`) com `uridecodebin`.
- O H.265 da Yoosee precisa de um decodificador que o Fedora não traz por padrão: `gstreamer1-plugin-libav` ou `gstreamer1-plugins-bad-freeworld`, do RPM Fusion.
- O README (`desktop/README.md:71-80`) não cita o GStreamer. Sem ele, o vídeo falha com erro genérico.
- Correção: documentar os pacotes, declará-los como `Requires`/`Recommends` no RPM e mostrar um aviso específico quando o plugin faltar.

**M7. Ainda há módulos monolíticos, contra o padrão modular por assunto.**
- `forms/http/http.rs` tem 2911 linhas; `modulos/http/runner.rs`, 1621; `modulos/http/intercambio.rs`, 1456.
- Sugestão:
  - dividir `http.rs` em `forms/http/{colecao,envio,resposta,websocket,runner}.rs`;
  - dividir o `intercambio` em `curl.rs`, `postman.rs` e `react.rs`.

### BAIXO

- **B1. Testes duplicados no nome:** `tests/http_troca_item.rs` e `tests/http_trocar_item.rs`. Unificar.
- **B2. Senha da câmera dentro do pipeline:** a URL com senha vai no texto do `gst_parse_launch` (`aylis-media/src/gst.rs:256`), que fica visível com `GST_DEBUG`.
  - Não há injeção, porque aspas e barras são escapadas.
  - Usar a ponte ou as propriedades `user-id`/`user-pw` evitaria a senha no texto.
- **B3. Fallback do Wayland (`compartilhado/janela.rs:42-60, 214-229`):**
  - O que está certo: só reabre com `DISPLAY` presente e marca a variável para não entrar em laço.
  - Risco: em máquina lenta ou no primeiro start com cache frio, 5 s podem disparar a troca para o X11 sem necessidade.
  - Sugestão: permitir `AURAFETCH_BACKEND=wayland|x11` e registrar o motivo.
- **B4. Renderizador por CPU:** `skia-cpu` em todo Linux custa CPU em janelas grandes e no vídeo. Aceitável como contorno, mas vale reavaliar com GPU no X11, onde o travamento de `eglSwapBuffers` não acontece.
- **B5. Pasta de dados:** `armazenamento.rs:30` cai em `temp_dir()` sem `HOME`. A coleção então iria para `/tmp`, que é compartilhado. Preferir erro explícito.
- **B6. Redirects do HTTP (`envio.rs:42`):**
  - Até 5 redirects; o ureq 2.12 remove `Authorization` e `Cookie` ao redirecionar.
  - Cabeçalhos próprios, como `X-API-Key`, seguem para outro host. Considerar removê-los quando o host mudar.
- **B7. Mudanças fora do git:** `AuraFetch.aylisproj` sem commit e `ANALISE.md`/`docs/qa/` fora do git.

### Pontos verificados e corretos

- **TLS:** rustls com aws-lc, raízes webpki mais as do sistema (`compartilhado/tls.rs:19-41`), erros em português.
- **Tamanho de resposta:**
  - corpo HTTP limitado a 50 MB (`envio.rs:29,79`);
  - mensagens de WebSocket a 16 MB (`websocket.rs:39`);
  - foto RTSP a 15 MB;
  - Runner limitado a 500 passos, 1000 repetições e intervalo de até 600 s.
- **Ping e impressão:** sem injeção de argumentos, porque `ler_host`/`host_ascii` recusam `-c 100 x` (`compartilhado/rede.rs:46`) e o ping usa `Command` sem shell.
- **Senha do RTSP:**
  - fica só no chaveiro (`rtsp/chaveiro.rs`);
  - as câmeras salvas ficam sem a senha (`rtsp/salvas.rs:40`);
  - a mensagem de erro do player mascara a senha (`forms/rtsp/rtsp.rs:276-281`);
  - os logs da ponte usam `sem_credenciais()`.
- **Segredos no repositório:** nenhum. Só credenciais de teste (`admin:x`) em `#[cfg(test)]`.
- **Arquivos temporários:** só os testes usam `temp_dir`.

---

## 2. Feito / parcial / pendente por tela

Legenda: ✔ feito e conferido no código · ◐ parcial · ✖ pendente.

| Tela | Feito (código confere com a doc) | Parcial | Pendente |
|---|---|---|---|
| Diagram | ✔ grafo de pastas, arquivos e dependências, cancelar, progresso e teto de arquivos (`modulos/diagram`) | ◐ prévia SVG sem QA visual | ✖ testes do conteúdo SVG |
| Ingest | ✔ árvore, tokens o200k, `RESUMO.md`, estado vazio | — | ✖ diálogo nativo de pasta sem QA |
| RTSP | ✔ sonda OPTIONS/DESCRIBE, vídeo, foto/MJPEG, PTZ ONVIF e Yoosee, salvas, chaveiro, ponte sem DESCRIBE (6 testes) | ◐ ponte com A1, A2, M3 e M4; vídeo e PTZ testados só com servidor local | ✖ QA com câmera real; dependências do GStreamer/H.265 |
| Rede | ✔ ping, porta, DNS por DoH, meu IP | ◐ DNS externo e Meu IP sem QA | — |
| Texto e dados | ✔ Codificar, Hash, JSON↔YAML (precisão arbitrária), Diff, Regex | — | — |
| Geradores | ✔ UUID v1/v4/v7, Senha, QR, EAN, UPC, Code 39/128 | — | — |
| Validação | ✔ CPF/CNPJ, JWT (ler e assinar), Cron | — | — |
| Etiquetas | ✔ ZPL/DPL, conversão, `^FH`, impressão TCP 9100 | ◐ Labelary sem QA | — |
| HTTP e Runner | ✔ coleções, ambientes e globais, auth herdada, todos os corpos, WS/WSS, cURL ↔ requisição, Postman v2, Runner declarativo (r11–r16 aprovadas) | ◐ cancelar sem abortar (M5); `http_runner` instável (M1) | ✖ segredos no chaveiro (A3); QA com servidores reais na internet |
| App/plataforma | ✔ tema, paleta Ctrl+K, atalhos, gancho de panic, fallback para X11, layout a partir de 760×640 | ◐ MCP de QA compilado no release (M2) | ✖ empacotamento (A4) |

---

## 3. Checklist de produção (Fedora)

- [x] `aylis-tool check` limpo.
- [ ] `cargo test` verde de forma estável (M1).
- [ ] A1 e A2 corrigidos, com teste de PLAY duplicado e de player que cai depois do PLAY.
- [ ] M3: geração no "Ver ao vivo".
- [ ] A3: segredos do HTTP no chaveiro.
- [ ] M2: MCP fora do build de release (feature `qa`).
- [ ] Commit do `.aylisproj` e decisão sobre versionar `ANALISE.md` e `docs/qa/`.
- [ ] LICENSE do projeto e auditoria de licenças:
  - `cargo deny check licenses` (não há `deny.toml`);
  - atenção à licença do aws-lc-rs (ISC/Apache, com partes OpenSSL) e às fontes embutidas.
- [ ] `cargo audit` (não estava instalado).
- [ ] `aura_fetch.desktop` (Name, Exec, Icon, Categories=Development;Network;) e ícones hicolor (`app-icon.png` existe na raiz).
- [ ] Pacote RPM:
  - `.spec` com `Requires: gstreamer1, gstreamer1-plugins-base/good, dbus`;
  - `Recommends: gstreamer1-plugin-libav` para H.265.
- [ ] Ou Flatpak, que traz o runtime GStreamer e acesso ao Secret Service pelo portal (exige `--talk-name=org.freedesktop.secrets`).
- [ ] Atualização: não há mecanismo. Usar repositório COPR (dnf) ou Flathub.
- [ ] README do usuário final (instalar, chaveiro, codecs) separado do README de desenvolvimento.
- [ ] QA manual com câmera Yoosee real (ao vivo, Parar/Ver em sequência, PTZ) e com diálogos nativos.
- [ ] Release com `strip` e `lto`; conferir que a feature `dev` está desligada.

## 4. Testes que faltam

- **Ponte:**
  - player que fecha a conexão depois do PLAY (o contador volta a 0);
  - PLAY duplicado;
  - dois clientes ao mesmo tempo;
  - `Drop` com o repasse ativo (as threads terminam).
- **RTSP:** callback de "Ver ao vivo" que chega depois de Parar.
- **HTTP:**
  - redirect para outro host (cabeçalhos);
  - resposta acima de 50 MB (corte);
  - cancelar seguido de envio novo;
  - servidor lento (sem threads acumuladas).
- **Runner:** Parar repetido com `repetir` alto; teste temporal sem `advance` fixo.
- **Persistência:** segredos ausentes do `workspace.json` depois de A3; workspace corrompido ou truncado.
- **Fallback do Wayland:** teste unitário da decisão de `vigiar_abertura` (já existe `tests/janela.rs`, só para o layout).
- **Diagram:** conteúdo do SVG (snapshot).

## 5. Padrões do dono

- **Modular por assunto:** os `modulos/<assunto>` espelham as telas, como pede o padrão. O desvio está nos arquivos grandes do HTTP (M7).
- **Regions com comentário:** presentes nos módulos de lógica. Faltam em `forms/texto/texto.rs`, `forms/validacao/validacao.rs` e `forms/etiquetas/etiquetas.rs`, que são pequenos; os `mod.rs` não precisam.
- **4 espaços:** rustfmt padrão, sem desvios.
- **Componentes globais:** `compartilhado/` (avisos, texto, rede, tls, arquivo, janela, paleta) é usado por todas as telas. Bom.

---

## 6. Veredito

**Pronto para uso pessoal diário; ainda não pronto para distribuição.**

O núcleo é sólido:
- 0 panics alcançáveis;
- limites de tamanho e TLS corretos;
- senha do RTSP no chaveiro;
- 16 rodadas de QA.

Para distribuir com "fluxo completo e zero bug", faltam:
1. corrigir A1 e A2 na ponte (vazamento de sessão na câmera, que é o fluxo da Yoosee);
2. levar os segredos do HTTP ao chaveiro (A3);
3. tirar o MCP do release (M2);
4. estabilizar o teste do Runner (M1);
5. empacotar: `.desktop`, RPM ou Flatpak, dependências do GStreamer/H.265 e LICENSE (A4, M6).

As correções 1 a 4 são pequenas, de horas. O empacotamento é o maior trabalho que falta.
