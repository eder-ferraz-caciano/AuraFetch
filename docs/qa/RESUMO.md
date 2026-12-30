# QA do AuraFetch desktop — resumo das 16 rodadas (17–18/12/2026)

App: reescrita do AuraFetch em Aylis 0.26 + Rust (`desktop/`), branch `feat/desktop-aylis`.
Cada rodada foi um QA externo "às cegas" pelo servidor MCP do próprio app, seguido de correções
(um commit por grupo, com check, build e testes) e de um QA interno: o laço de erros com 189 passos
de atalho (330 passos desde a r12, com o HTTP), rodado no build release. As rodadas 1–10 cobriram as
15 ferramentas; as rodadas 11–16 cobriram o cliente HTTP (coleção, envio, WebSocket) e o Runner.

## Estado final

- **Veredito da rodada 10: "pronto para uso pessoal diário".**
  - Nenhum bug crítico ou alto.
  - 0 panics nas 10 rodadas de fechamento.
  - Smoke test aprovado nas 15 ferramentas.
- **Os itens finais do r10 também foram corrigidos:**
  - RTSP com "Lembrar senha" no chaveiro do sistema;
  - aviso de "digite a senha";
  - ✔ só com DESCRIBE 2xx;
  - timeout no ao vivo;
  - código das Etiquetas com 200 px em 760×640;
  - quatro sugestões de UX.
- **Testes automáticos:**
  - cerca de 100 testes de módulo;
  - telas, navegação e senders;
  - layout em 4 tamanhos;
  - fuzz sem pânico com mensagens limpas;
  - fluxos de ponta a ponta sem janela.
- **Memória:** cerca de 90 MB em uso normal.
  - Com cargas extremas a memória se estabiliza: três leituras seguidas de uma pasta com 12 mil arquivos ficam em ~340 MB, sem crescer.
  - Depois de limpar, de 70 a 90 MB ficam retidos pelo alocador do glibc, não pelo app.

- **Veredito da rodada 16 (HTTP e Runner): aprovado para uso diário.**
  - Todos os achados da r15 foram corrigidos, sem panic.
  - RSS de 158 a 174 MB com 8 respostas de 5,7 MB; cerca de 97 MB no laço interno.
  - O acabamento pedido na r16 também foi feito: aviso neutro para a resposta descartada, com "Enviar de novo"; caminho do Binário legível em 760 px; Parar diz qual passo foi interrompido.

## As rodadas

| Rodada | Achados principais | O que mudou |
|---|---|---|
| r1 | **Crítico:** o app congelava depois de editar o Cron. JWT com o estado anterior na tela, payload editado perdido, erros sem aviso. CPF com dígitos repetidos com mensagem enganosa. | Correções no JWT e no CPF/CNPJ; campo de caminho no Diagram/Ingest; tema e ícones (etapas visuais 1–2). |
| r2 | **Crítico:** congelamento ao trocar de ferramenta com Ctrl+7. | Atalhos passam por `poster().post` (nada muda o mesmo form dentro do `on_key_down`). |
| r3 | **Crítico:** o congelamento continuava na sequência Ctrl+1..8. | **Causa raiz achada:** `eglSwapBuffers` bloqueado com a janela escondida no Wayland. Renderizador `cpu` no Linux. |
| r4 | **Crítico:** atalhos paravam depois de um erro. **Altos:** overflow no Códigos e sender errado no Diff. | Timer `tmrFilaPosts` removido; gancho de panic com aviso na tela; `tests/senders.rs`; Diagram/Ingest com cancelar, progresso e teto de arquivos. |
| r5 | Ingest/Diagram sujos depois de erro; injeção em ZPL/DPL; 867 MB no JSON↔YAML; números do JSON alterados. | Realce desligado em linhas enormes; ZPL com `^FH`; Formatar/Minificar preservam números; janela com tamanho mínimo. |
| r6 | Teclas perdidas nas Etiquetas; Enter sem ação; números grandes no YAML; layout quebrado abaixo do mínimo (Wayland). | Layout fluido a partir de 760×640 e `tests/layout.rs`; Enter aciona; precisão arbitrária no JSON↔YAML. |
| r7 | Larguras estreitas em 760×640; trocar ZPL↔DPL perdia o código. | Conversão ZPL↔DPL; teste "nenhum controle estreito" lendo os forms; JWT empilhado. |
| r8 | **Panic no Hex** com "ação"; colunas apertadas; validação de códigos de barras. | Fatiamento por caractere e auditoria de `&str[..]`/`unwrap`; fuzz `tests/sem_panico.rs`; validação própria de EAN/UPC/Code 39/128; checklist de consistência (gera ao abrir, Copiar só com conteúdo). |
| r9 | Tamanho das Etiquetas não ia para o código; contagem do Ingest divergente; ~10 baixos (mensagens, portas, IDN, RTSP). | `texto::valor()` único para valores digitados; Etiquetas aplica `^PW`/`^LL`; Ingest com estado vazio; erros de RTSP à vista. |
| r10 | Fechamento. **Médio:** câmera salva conecta sem senha e sem aviso. Baixos de RTSP e Etiquetas. | Chaveiro do sistema (Secret Service), aviso de senha, veredito do DESCRIBE, timeout do ao vivo, UX final e README. |
| r11 | Primeira rodada do HTTP: coleção, envio, variáveis, importação do React e do Postman. | Coleção no formato do AuraFetch React (0600), variáveis no escopo do Postman, cancelar envio. |
| r12 | **Altos:** layout com resposta de 0 px em 760×640 e mensagens cruas. | Painel de cURL encolhe com as abas; erros de envio em português. |
| r13 | WebSocket caía ao trocar de item; export sem contexto; CA própria não aceita. | WebSocket e resposta guardados por requisição; CA do sistema (rustls-native-certs); janela centrada no X11. |
| r14 | Runner: passos com nome repetido, falha escondida, 4xx sem asserção passava. | Runner declarativo sem JavaScript (boa e o processo filho saíram); `passo X [2]`; "Parou na falha"; fonte mono embutida. |
| r15 | **Alto:** editor da query GraphQL com 17 px (0 px em 760×640). **Médio:** Parar esperava os 30 s do passo. | Variáveis ao lado da query e teste de altura mínima em todo tipo de corpo; Parar solta o passo na hora; limite de corpos grandes guardados. |
| r16 | Aprovado. Três baixos: vírgula na resposta descartada, Binário estreito em 760 px, Parar sem o nome do passo. | Aviso neutro com "Enviar de novo", combo e botão menores em janela estreita, "■ Parado em <passo>". |

## Causas raiz que valem para outros apps Aylis

1. **Renderização por GPU com vsync no Wayland.**
   - Com a janela minimizada ou escondida, o Mesa espera o frame callback dentro do `eglSwapBuffers`, e o compositor não manda o callback.
   - A thread de UI fica bloqueada para sempre e leva junto os posts, os timers e o MCP.
   - Parecia "fila de posts perdida" e "evento adiado" (r1–r3), mas era isto.
   - Contorno: `render.linux: "cpu"`.
2. **Eventos adiados no mesmo form.**
   - Mudar um componente do próprio form dentro de um handler (por exemplo `set_item_index` no `on_key_down`) adia o `on_change`.
   - Um `process_posted()` chamado dentro de um handler (o timer de contorno) fazia todo evento do form virar "adiado", e as teclas, que são eventos-pergunta, se perdiam (r4).
   - Regra: agir pelo `poster().post(...)` e nunca drenar a fila dentro de um handler.
3. **Sender errado.**
   - Um handler declarado com `Memo` estava ligado a um `CodeEditor`.
   - O tipo errado compilava e falhava em tempo de execução.
   - `tests/senders.rs` confere o sender de todo handler contra a classe do componente no form.
4. **Fatiamento de texto por bytes.**
   - `&texto[..n]` com `n` no meio de um caractere UTF-8 ("ação", emoji) gera panic.
   - Hex, cortes de prévia e mensagens passaram a cortar por caractere.
   - O fuzz com controle, bidi, emoji e 120 mil caracteres cobre todas as funções de entrada.

Outros padrões que se repetiram:
- Estado da operação anterior ficava na tela depois de um erro.
- Botões ficavam habilitados sem conteúdo.
- Mensagens apareciam em inglês ou com o valor cru.
- Faltava estado vazio.

Cada um virou uma regra geral, por exemplo `texto::valor()`, o `habilitar()` por conteúdo e os `estados::mostrar` nas ferramentas.

5. **winit reescreve `WM_NORMAL_HINTS` no X11.**
   - No build release, a posição escrita pelo app logo depois de abrir a janela é desfeita pelo winit.
   - A janela é centrada com `MoveTo` pela RandR; as dicas ficam como limitação conhecida.
6. **Wayland sem resposta trava a abertura da janela.**
   - O app espera o primeiro tique de um timer por 5 s e, sem ele, reabre pelo X11 (Xwayland).

## Não coberto pelo QA

- Diálogos nativos (escolher pasta, salvar).
- Câmera real: vídeo ao vivo e PTZ. Foram testados só com servidores RTSP locais.
- DNS externo e "Meu IP".
- Labelary.
- Conteúdo visual da prévia SVG.
- HTTP: diálogos nativos de arquivo do corpo Binário e servidores reais na internet (só servidores locais).
