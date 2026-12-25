# QA desktop: rodada de confirmação de produção (r18), 2026-12-24

- **Código testado:** branch `feat/desktop-aylis`, HEAD `62179cc`.
- **Binários:**
  - `cargo build --release --features qa`;
  - um segundo binário sem `qa`, para testar o MCP.
- **Ambiente:**
  - Wayland nativo, com `AURAFETCH_DADOS=…/scratchpad/qa-aura-r18-dados`;
  - dirigido pelo MCP de QA (`ui_*`) em 127.0.0.1:7360.
- **Servidores de teste:** HTTP próprio em 127.0.0.1:47381 e um servidor RTSP falso que responde 401 em 127.0.0.1:47554. Os dois já foram encerrados.
- **Câmera real:** `rtsp://192.168.1.51:554/onvif1`, sem senha.
- **Sem screenshots nem vídeo:**
  - a captura no Wayland é negada, como na r17;
  - o vídeo foi medido por `vidCamera.position()`/`playing()`;
  - nenhum arquivo de imagem da câmera foi gravado.
- **Encerramento:** todos os processos que subi foram encerrados pelo PID (app qa duas vezes, app sem qa, dois servidores).
- **`~/.config/aura_fetch/storage.json`:** o mtime (1798155984) e o sha256 (`e8899331…`) ficaram idênticos antes e depois da rodada.

## Placar dos relatórios anteriores

Legenda: ✔ corrigido (reproduzido e conferido) · ◐ parcial · ✖ ainda falha · — não reteste.

### QA de usuários (r17)

| Item | Status | Evidência desta rodada |
|---|---|---|
| ALTO: ao vivo congela depois de Parar → Ver ao vivo rápido, com "✔ Ao vivo" falso | ✔ | Veja abaixo. Com 0,2 s de intervalo, 28 ciclos com prazo de 30 a 45 s: **28/28 voltaram a andar**, em 5 a 17 s, e houve **0 casos de "✔ Ao vivo" com o player parado**. O vigia reconecta ("↻ … reconectando") quando a posição para. |
| MÉDIO: câmeras e tema fora de `AURAFETCH_DADOS` | ✔ | O `storage.json` foi criado em `qa-aura-r18-dados/` com `rtsp.salvas` e `preferencias.tema`. A lista abriu vazia, sem câmeras de outra instância. O arquivo do dono não mudou: mesmo mtime e mesmo hash. |
| MÉDIO: a memória não volta depois da câmera | ✔ (câmera) | Ao vivo: de 404 a 436 MB. Parado: **168 a 186 MB** (2 s, 10 s, 30 s e 60 s depois), estável em 4 ciclos (r17: de 490 a 550 MB parado). Há um vazamento novo, sem relação com a câmera: veja o MÉDIO N1. |
| BAIXO: Copiar do JSON↔YAML habilitado vazio | ✔ | Copiar fica desabilitado sem resultado (e também no Codificar, no Hash e no Diff); a mensagem é "Nada para copiar". |
| BAIXO: nome da variável inclui o resto da URL | ✔ | "✖ Não enviado: A variável {{naoexiste}} não tem valor". |
| BAIXO: status só "✖ Não enviado" | ✔ | O motivo vai no `lblStatus` (por exemplo, "✖ Não enviado: A URL está vazia"). |
| BAIXO: JSON inválido enviado sem aviso; header sem ":" ignorado | ✔ | O Console avisa "⚠ O corpo não é um JSON válido (linha 1, coluna 10); vai assim mesmo" e também sobre a linha de header sem ":". |
| BAIXO: erros em inglês no Diagram e no Ingest | ✔ | 5000 caracteres → "o nome do arquivo é inválido ou longo demais". NUL → "o caminho tem um caractere inválido". |
| BAIXO: textos do RTSP | ◐ | Detalhes na lista abaixo da tabela. |
| BAIXO: RTSP apertado em 760×640 | ✔ | O combo de câmeras salvas passou de 96 para 218 px, o vídeo de 312×174 para 402×218 e o painel lateral para 230 px. 0 problemas do `ui_tree` nas 9 telas em 760×640, 1200×765 e 1920×1080. |
| BAIXO: Etiquetas "Config CI" | ✔ | A lista começa em "Largura: 800 dots". |
| BAIXO: Etiquetas, contagem do DPL | ✔ | "11 elementos viraram 13", e a lista tem 13. Avisa que o QR ficou de fora. |
| BAIXO: tokens sem separador; "Lendo 633" contra 336 | ✔ | "762,5 mil tokens". Durante a leitura aparece "401 arquivos examinados" e o resultado diz 256 arquivos, agora com a palavra certa. |
| BAIXO: HTTP "0 ms" | ✔ | "0,5 ms" e "0,9 ms". |
| BAIXO: porta da URL na Rede | ✔ | `http://127.0.0.1:47381/x` com a porta vazia → "✔ 127.0.0.1:47381 aberta". |
| BAIXO: placeholder e erro do Runner | ✔ | O placeholder mostra `espera status = 200`. O erro diz "falta o operador (=, !=, contém, < ou existe): escreva espera status = 200". |
| BAIXO: JWT em UTC | ✔ | "2026-12-24 20:53:20 (horário local; 2026-12-25 00:53:20 UTC)". |
| BAIXO: Duplicar vai para o fim | ✔ | "Primeira (cópia)" fica logo abaixo de "Primeira". |

**Textos do RTSP (BAIXO parcial):**
- O 401 agora diz "A câmera pede usuário e senha (401)", sem parênteses aninhados. ✔
- Remover pede confirmação e confirma "✔ … removida". ✔
- Ao trocar para Yoosee, o diagnóstico mostra a dica da Yoosee. ✔
- A foto aparece como "134 B". ✔
- **Ainda falha:** com a porta 80 fechada, a mesma frase sai **duas vezes** no diagnóstico ("A porta 80 da câmera está fechada (conexão recusada)…" no título e repetida no corpo).

### Revisão de engenharia

| Item | Status | Evidência |
|---|---|---|
| A1/A2: contador e sessão da ponte (PLAY duplicado, player que cai) | ✔ (código e efeito) | O código tem `SessaoNaCamera` com `Drop` (`ponte.rs:80`) e trata `"PLAY" if camera.is_some()` (`ponte.rs:362`). No uso, mais de 40 aberturas e paradas seguidas não deixaram a câmera presa. |
| A3: segredos do HTTP no chaveiro | ✔ | Detalhes na lista abaixo da tabela. |
| A4: empacotamento | ◐ (só leitura) | Detalhes na lista abaixo da tabela. |
| M1: `http_runner` instável | ✔ | `cargo test --release --test http_runner` passou 4 de 4 vezes. |
| M2: MCP no release | ✔ | O binário sem `--features qa`, com `AURAFETCH_QA_TOKEN` definido, **não abre a porta 7360**: `ss` não mostra listener, o curl recebe 000 e o processo não tem nenhuma porta aberta. O binário com `qa` abre a 7360 normalmente. |
| M3: geração no Ver ao vivo | ✔, com ressalva | Há `geracao` (`rtsp.rs:194,217,892`). O botão fica desabilitado durante "Conectando…", então não é possível parar nessa fase (veja Sugestões). Em 7 de 7 paradas durante "Abrindo…", o vídeo ficou parado. Veja também o achado N3. |
| M4: ponte sem autenticação | ✔ | Com o ao vivo ativo, uma 2ª conexão na porta da ponte (`OPTIONS rtsp://127.0.0.1:<p>/`) foi fechada sem resposta, e o vídeo continuou andando. O código tem caminho secreto e aceita um cliente só. |
| M5: Cancelar não aborta a requisição em voo | ◐ | 10 Cancelar contra `/slow` (40 s): as threads foram de 8 para 15 e voltaram a 8 só depois do prazo. A resposta é descartada, mas as threads e os sockets continuam acumulando. |
| M6: GStreamer e H.265 no Fedora | ✔ (doc) | O README tem a seção "Vídeo ao vivo: GStreamer e H.265". O `.spec` tem `Requires` base/good e `Recommends: gstreamer1-plugin-libav`. Não testei a mensagem de plugin ausente, porque não removi o pacote. |
| M7: módulos monolíticos | ◐ | `forms/http/http.rs` caiu de 2911 para 1787 linhas, e o resto do HTTP foi dividido por assunto. O `http.rs` ainda é grande. |
| B1: testes duplicados | ✔ | Sobrou só `tests/http_troca_item.rs`. |
| B5: `temp_dir` sem HOME | ✔ (código) | `armazenamento.rs:41` devolve um erro explícito e há teste. |
| B7: mudanças fora do git | ✖ | `desktop/AuraFetch.aylisproj` continua modificado sem commit, e `ANALISE.md` e `docs/qa/` continuam fora do git. |
| B2, B3, B4, B6 | — | Não retestei. |

**A3, segredos do HTTP:**
- O `workspace.json` grava `"token": "🔒 no chaveiro do sistema"` e `"password": "🔒 no chaveiro do sistema"`. Nenhuma ocorrência do token de teste no arquivo.
- O Export sai com `token: ""` e `password: ""`, em 0600, e pergunta "Exportar de novo com eles?".
- Depois de fechar e reabrir o app, o token voltou do chaveiro.
- **Ressalvas:**
  - não existe "variável secreta" de ambiente: as variáveis continuam em texto puro;
  - BAIXO N4.

**A4, empacotamento (só li os arquivos, não instalei nada):**
- Existem:
  - `empacotamento/linux/aurafetch.desktop` (Categories=Development);
  - `aurafetch.png`;
  - `aurafetch.spec`, que instala binário, .desktop, ícone hicolor 256 e LICENSE;
  - `gerar-rpm.sh`;
  - `desktop/LICENSE` (MIT);
  - no README, a seção "Instalar (Fedora, RPM)".
- Pendências:
  - o `URL:` do `.spec` é só `https://github.com/`, um placeholder;
  - o `StartupWMClass=aura-fetch` não foi conferido contra o app_id real;
  - não há `cargo deny`/`cargo audit` nem mecanismo de atualização;
  - não gerei o RPM.

## Achados novos

### [MÉDIO] N1: erro de requisição com URL enorme põe a URL inteira na mensagem e retém cerca de 400 MB de RAM
- **Onde:** HTTP > Enviar.
- **Passos:**
  1. Use a URL `http://127.0.0.1:47381/echo?q=` seguida de 20 000 "é" (cerca de 120 KB depois do percent-encoding).
  2. Clique em Enviar. O servidor de teste corta a conexão.
- **Esperado:**
  - uma mensagem curta em português;
  - a memória estável.
- **Obtido:**
  - O `lblStatus` recebe "✖ Falha na requisição: http://127.0.0.1:47381/echo?q=%C3%A9…(120 KB)…: Network Error: Unexpected EOF". A mensagem traz a URL inteira e o final em inglês.
  - O RSS foi de **174 para 575 MB** nesse único envio e não voltou. Medi duas vezes, em instâncias diferentes: 186 → 750 MB e 174 → 575 MB. Os outros passos medidos (6 MB de resposta, regex, 1000 UUIDs, Ingest e Diagram do repositório) somaram menos de 70 MB.
- **Provável causa:** `rust/src/modulos/http/envio.rs:269-272`. O ramo `_ => "Falha na requisição: {}"` repassa o texto do ureq (`erro_pt` não traduz "Unexpected EOF" nem corta a URL). O custo de memória vem provavelmente do layout de um rótulo com 120 KB de texto.

### [BAIXO] N2: no RTSP, a mensagem de porta 80 fechada sai duplicada
- **Passos:** URL `rtsp://127.0.0.1:554/x`, porta HTTP 80 (fechada), Foto.
- **Obtido:** "Foto pelo HTTP / ✖ A porta 80 da câmera está fechada (conexão recusada): …" e, logo abaixo, a mesma frase de novo.

### [BAIXO, não reproduzido sob demanda] N3: mensagens de ações que o teste não fez
- **O que vi:** durante os ciclos de Ver ao vivo/Parar, o diagnóstico mostrou, sem nenhum clique meu em PTZ ou Testar:
  - "✔ PTZ Yoosee: a câmera aceitou o comando …" (3 vezes);
  - "✖ Informe a porta ONVIF (ou use Descobrir)" (1 vez, com o PTZ em ONVIF);
  - uma vez, "✔ rtsp://192.168.1.5…", no formato do Testar.
- **Também observado uma vez:** uma parada durante "Abrindo…" foi seguida, 10 s depois, por "Parar / ✔ Ao vivo" com o vídeo tocando.
- **O que o código diz:** esses textos só saem de `btnPtz_pointer_down` (`rtsp.rs:749`), de `btnPtzParar`/`pointer_up` e do Testar, ou seja, de eventos de ponteiro.
- **Tentativas de reproduzir:** numa caçada dedicada (6 ciclos com leitura a cada 0,15 s, e depois mais 7 paradas), não apareceu de novo.
- **Hipóteses:** o `ui_click` do MCP entregaria eventos de ponteiro a outro controle, ou alguém mexeu na janela durante o teste.
- **Por que importa:** se houver movimento real, a câmera pode ter girado sem comando do usuário. Vale perguntar ao dono se usou a janela e testar à mão.

### [BAIXO] N4: depois de "Incluir segredos", a barra de confirmação continua na tela
- **Passos:** Exportar, depois "Incluir segredos".
- **Obtido:**
  - o arquivo é regravado com os segredos;
  - a barra continua perguntando "O export saiu sem senhas e tokens. Exportar de novo com eles?";
  - não aparece nenhuma confirmação de que saiu com segredos.
- **Também:** apagar o token e a senha e voltar para "Nenhuma" continua gravando `"🔒 no chaveiro do sistema"` no JSON.

## Teste livre (4 chapéus, 9 telas)

| Tela | O que fiz | Resultado |
|---|---|---|
| Diagram | vazio, inexistente com acento e emoji, `/root`, 5000 caracteres, NUL, repositório real | ok, mensagens em português |
| Ingest | o repositório `desktop/`, os mesmos caminhos ruins; RSS de 90 → 151 MB | ok |
| RTSP | ao vivo real (24 a 33 s andando sem parar), 28 ciclos de 0,2 s, Testar contra um 401 falso (6 s), Foto local (134 B), porta 80 fechada, Salvar/Remover com acento, PTZ ONVIF sem porta, sonda na ponte | ok, exceto N2 e N3 |
| Rede | Testar porta a partir de uma URL | ok |
| Texto e dados | Base64 com emoji e bidi (conferido), decodificação inválida, SHA-256 com acento (conferido), regex `(a+)+$` em 20 000 caracteres (1 s), padrão inválido | ok |
| Geradores | UUID com 0, -5, 1001 e 3 (corrige para 1 e 1000), senha sem grupos ("✖ Marque ao menos um grupo", com Gerar desabilitado), tamanho 1 → 4 | ok |
| Validação | JWT HS256 com datas locais e UTC, "Vale por mais 13 min" | ok |
| Etiquetas | modelo, ZPL→DPL | ok |
| HTTP | Bearer e Basic (`dTpw` conferido no servidor), chaveiro, export com e sem segredos, reabrir o app, Cancelar no lento, 3 cliques rápidos com resposta de 6 MB, URL de 120 KB, Runner sem operador, Duplicar | ok, exceto N1 e N4 |
| Janela | 760×640, 1200×765 e 1920×1080 nas 9 telas: 0 controles pequenos, fora da janela ou sobrepostos; tema persistiu depois de reabrir | ok |

**Robustez:**
- 0 panics; o log só tem linhas da `ponte`.
- A janela nunca fechou sozinha.

## Não testado
- Screenshots, contraste e foco por Tab: a captura no Wayland é negada.
- Movimento físico do PTZ, e se a câmera de fato se moveu em N3.
- O aviso de plugin H.265 ausente (exigiria remover o pacote).
- Gerar e instalar o RPM; o `StartupWMClass` contra o app_id real.
- Diálogos nativos: Escolher pasta, Salvar, SVG e foto.
- Rede externa: Labelary, Meu IP, DNS público, HTTPS e WSS reais.
- B2, B3, B4 e B6 da revisão; `cargo deny` e `cargo audit`.

## Sugestões de UX
- Durante "Conectando…", o botão fica desabilitado e continua dizendo "Ver ao vivo". Para um host sem rota, o usuário espera cerca de 5 s sem poder cancelar. Melhor: mostrar "Cancelar" e deixar parar.
- Cortar URLs longas nas mensagens de erro, por exemplo nos primeiros 120 caracteres seguidos de "…".
- Depois de "Incluir segredos", fechar a barra e dizer "✔ Exportado com senhas e tokens".
- Marcar variáveis de ambiente como secretas, para que elas também vão ao chaveiro.

## Veredito

**Pronto para produção: SIM, com ressalvas, para uso pessoal e instalação pelo RPM gerado localmente.**

Os dois bloqueadores da r17 estão corrigidos e reconferidos com a câmera real:
- **Congelamento:** 28/28 ciclos de 0,2 s voltaram a andar e nunca houve "✔ Ao vivo" com o player parado.
- **Isolamento de dados:** o arquivo do dono ficou intacto.

Também estão corrigidos:
- a memória depois da câmera;
- os segredos do HTTP no chaveiro;
- o MCP fora do build normal;
- o teste instável.

Antes de distribuir para terceiros, recomendo:
1. corrigir N1 (URL enorme no erro, com cerca de 400 MB retidos);
2. esclarecer N3 com um teste manual do PTZ;
3. fazer o commit do `.aylisproj` (B7) e preencher o `URL:` do `.spec`;
4. decidir sobre M5 (threads órfãs até o prazo).

Nenhum desses é CRÍTICO ou ALTO.
