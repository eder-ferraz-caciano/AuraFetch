# Onde parou: RTSP e detecção de objetos

Atualizado em 30/12/2026. Branch `feat/deteccao-objetos`; o app fica em `desktop/`.

## Pronto
- **Tela cinza do H.265:** a emenda dos quadros perdidos roda na ponte local (`rust/src/modulos/rtsp/ponte.rs`
  e `emenda_rtp.rs`), portada do myopsee (MIT, ver `NOTICE`). A ponte sem DESCRIBE da Yoosee 38.1.45 continua.
- **Decodificador próprio** (`gstreamer.rs`): cancela a abertura e fecha sem travar.
- **Rodadas 1 a 3 do QA às cegas:** corrigidas (última em `a82a935`).
- **Teste instável `player_que_some_encerra_a_sessao`:** a câmera falsa dividia o processo com o GStreamer, e o
  carregamento dos plugins segurava a criação de threads dela. Os testes de sessão agora ficam em
  `rust/tests/rtsp_sessao.rs`, sem GStreamer. Teste novo que mede tempo de RTSP vai lá.

- **Rodada 4 do QA, limitada aos 9 itens da rodada 3 (decisão do Eder):** os 9 estão ok. A ordem do Tab falhou,
  foi corrigida em `bdf0dde` e conferida na janela. Suíte desse commit: 295 testes, 0 falhas. A exploração livre
  da tela não foi refeita nesta rodada.
- **Memória do app real com a detecção:** 373 MB de mediana (373 a 383), sem crescimento em 39 minutos. A medição
  foi interrompida a pedido, antes dos 45 previstos.

## Falta
- **Câmera real:** nada disto foi testado nela. Os passos são do Eder: `h265-roteiro-ao-vivo.md` e
  `deteccao-roteiro-ao-vivo.md`.

## Limites conhecidos
- Vídeo com várias referências por quadro pode ficar com a cor fraca perto da perda; quadros B não são tratados.
- H.265 só por UDP toca direto na câmera, sem a emenda.
- Senha num formato ambíguo (`?p=X`) não tem como ser reconhecida com certeza; na dúvida, o app esconde.

## Para continuar no Windows
Nada foi compilado nem testado no Windows. Pelo código, isto precisa de trabalho:

| Onde | O que é do Linux |
|---|---|
| `modulos/rtsp/gstreamer.rs` | Usa `dlopen`/`dlsym` sem `cfg` e nomes `lib*.so.0`. **No MSVC não deve nem ligar (link).** Trocar por `LoadLibrary`/`GetProcAddress` (ou `libloading`) e pelos nomes das DLLs do GStreamer. |
| `modulos/deteccao/motor.rs` | O padrão é `libonnxruntime.so.1`. A variável `AURAFETCH_ONNXRUNTIME` aponta para outra biblioteca. |
| `modulos/http/armazenamento.rs` | A pasta de dados vem de `XDG_DATA_HOME` ou `HOME`, sem `APPDATA`. `AURAFETCH_DADOS` resolve por enquanto. |
| `modulos/deteccao/cpu.rs`, `compartilhado/memoria.rs` | Leem `/proc`: sem ele, a CPU e a memória não são medidas. |
| `empacotamento/linux` | Só há pacote RPM; falta o instalador do Windows. |

Fora do git, para levar ou refazer: o modelo `yolox_tiny.onnx` (o endereço e a soma SHA-256 estão no `README.md`),
as câmeras salvas (`storage.json`) e as senhas, que ficam no chaveiro do sistema e precisam ser digitadas de novo.
Os relatórios `docs/qa/QA-deteccao-*` e `QA-h265-*` também são locais (`.gitignore`).
