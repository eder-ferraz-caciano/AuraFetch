# Detecção de objetos — relatório final (2026-12-25)

Branch `feat/deteccao-objetos`, commits locais (sem push) de `c902aff` a `2b3954e`.

## O que está pronto
- **Modelo:** YOLOX-tiny (Megvii, Apache-2.0, release 0.1.1rc0), 416×416, 80 classes COCO.
  O SHA-256 `427cc366…b0f7` é fixo no código. Outro arquivo é recusado antes do ONNX Runtime,
  com status e toast (o hash obtido, o esperado e o que fazer). Só os testes, por código,
  aceitam outro hash.
- **Motor:** ONNX Runtime do sistema (`/usr/lib64/libonnxruntime.so.1`), carregado em tempo
  de execução. Nada é baixado no build.
- **Pré-processamento conferido com o YOLOX:** letterbox no canto de cima com cinza 114, BGR de 0 a
  255. Com este arquivo, a normalização ImageNet não acha nada, e o teste prova isso.
- **Pós-processamento conferido:** grade 8/16/32, `(xy+grade)·stride`, `exp(wh)·stride`,
  confiança = objeto × classe, NMS por classe com 0,45.
- **Lentes:** só o quadro com duas imagens 16:9 empilhadas (câmera dupla 1920×2160) é dividido.
  Vídeo em pé é uma lente só.
- **Na tela:** liga/desliga, filtro por grupo, confiança, zonas (desenhar, apagar com confirmação
  e prazo), alertas (pés dentro da zona, no máximo um por minuto), histórico com miniatura e
  status com fps, ms, lentes e CPU da máquina.

## Testes
- `tests/deteccao_referencia.rs` usa o modelo real e pula sem ele. Casos:
  - foto de domínio público: pessoa ≥ 0,90 com caixa fixa (IoU > 0,9) e gravata;
  - imagens lisas e ruído: nada;
  - a mesma foto na lente de baixo da câmera dupla, na posição certa do quadro.
- Testes de unidade de pré e pós-processamento, lentes, hash, trabalhador (descarte sob carga,
  FPS máximo, análise em curso descartada no recomeço) e contagem de quadros que não volta.
- Suíte completa: **261 testes, 0 falhas**, com e sem `--features qa`, rodada com `--no-fail-fast`.
  `aylis-tool check`: 0 erros. Build: 0 avisos.

## Desempenho (CPU de 12 núcleos, 4 threads de inferência)
| Quadro | Tempo por quadro | Observação |
|---|---|---|
| 1080p | 25 ms (modelo 23 + preparo 1,8) | ~4 núcleos durante a análise |
| Câmera dupla 1920×2160 | 49 ms (duas lentes) | |
| No app, até 8 análises/s, 1080p | — | ~1,5 núcleo no total (vídeo + detecção) |

**Memória (VmRSS, release, 1080p a 15 fps):** só o vídeo, ~240 MB. Com a detecção, ~345 a 370 MB no
primeiro minuto. **Ponto em aberto:** em 20 min ligada, a memória subiu até 475 MB (e até 460 MB com
blocos de 1 MB ou mais sempre por mmap, `M_MMAP_THRESHOLD`, que ficou). São ~5 MB por minuto, sem
estabilizar. Medições curtas (3 a 6 min) e 20 ciclos de liga/desliga ficaram estáveis. Já descartado:
textos novos no status (20 mil textos: +9 MB, depois parou) e as miniaturas (320 px). O próximo passo é
uma medição A/B (com e sem caixas, com e sem alertas) e um heaptrack. A sessão gráfica caiu antes da A/B.
Tem que ser resolvido antes de deixar a detecção ligada por dias.

## QA às cegas (6 rodadas, pelo MCP de QA do próprio app, com RTSP local do VLC)
| Rodada | Achados | Principais correções |
|---|---|---|
| r1 | 1 ALTO (o teste da tela quebrou com o hash fixo) | override de hash só por código |
| r2 | 1 ALTO, 5 MÉDIOS, ~10 BAIXOS | congelamento ao trocar o vídeo, caixas velhas, 404 imediato, layout com rolagem, janela mínima 760×720 |
| r3 | 4 MÉDIOS, ~7 BAIXOS | memória (sessão reaproveitada, 2 arenas, malloc_trim), porta ONVIF digitada, imagem congelada reconecta, abas que cabem |
| r4 | 0 C/A/M, 7 BAIXOS | PTZ cita a porta, falhas trazem a aba Diag., contadores por vídeo, textos de senha |
| r5 | 0 C/A/M, 2 BAIXOS | status limpo no Parar, erro de endereço visível |
| r6 | 0 C/A/M, 2 BAIXOS | análise em curso descartada no Parar, Testar mostra o Diag. (as duas conferidas pelo MCP depois) |

Os relatórios estão em `docs/qa/QA-deteccao-2026-12-25*.md`, fora do git.

## Também neste trabalho
- **MCP de QA:** `qa_captura` e `qa_avisos`, os mesmos do Banco.
- **Pastas de teste:** os testes deixavam `/tmp/aurafetch-testes-<pid>` para trás (eram 839). Agora o primeiro
  teste de cada processo apaga as pastas de processos que já terminaram.
- **RTSP:** um 404 no DESCRIBE diz que o caminho não existe na hora. Sem quadro novo por 10 s, o app
  reconecta. A reconexão só fala de senha quando o endereço tem senha.
- **Janela mínima 760×720:** a barra lateral do Aylis não rola, e com 640 o HTTP sumia. Na janela
  mínima o vídeo fica com 352 px de largura (antes, 380), para as quatro abas laterais caberem.

## O que não foi testado (precisa do Eder ou de hardware)
- **Câmera real ao vivo:** exige a senha do RTSP. O roteiro está em `docs/deteccao-roteiro-ao-vivo.md`.
- **PTZ de verdade:** não há servidor ONVIF real aqui. Testamos só a descoberta com um ouvinte local.
- **Sem como testar aqui:** som, notificação do sistema, "Abrir pasta", tema claro, ordem do Tab, a
  limpeza automática do histórico (30 dias / 100 MB) e a mensagem do 461 (servidor que só aceita UDP).
