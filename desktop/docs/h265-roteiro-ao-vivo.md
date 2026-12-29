# Tela cinza do H.265 — roteiro para validar ao vivo (Eder)

Quando a câmera perde um quadro-chave, o decodificador inventava uma imagem cinza e só o que
se mexia aparecia, até o próximo quadro-chave. Agora a ponte local do AuraFetch faz os quadros
seguintes se apoiarem na última imagem boa. Isso já foi provado com vídeo sintético
(`rust/tests/rtsp_emenda.rs`). Falta a câmera de verdade, que precisa da sua senha: por isso
este passo é seu. A senha não vai para o log nem para o player.

## Abrir
Feche outros programas que usem a câmera (o app Yoosee pode ficar aberto, mas sem o ao vivo) e
abra pelo terminal, para ver o log:

```bash
cd ~/Documentos/GitHub/AuraFetch-deteccao/desktop/rust && cargo run --release
```

## Conferir
1. Em **RTSP** (Ctrl+3), cole o endereço (`rtsp://admin:SUA_SENHA@IP_DA_CAMERA:554/onvif1`) e
   clique em **Ver ao vivo**.
2. A aba **Diag.** deve dizer "✔ Ao vivo" e o caminho. Na Yoosee 38.1.45, "sem DESCRIBE, pela
   ponte local". Numa câmera H.265 comum, "padrão…, pela ponte local, que emenda os quadros
   H.265 perdidos".
3. Deixe 10 minutos, com alguém passando na frente. O esperado: a tela nunca fica cinza. Um
   rastro ou borrão que some em poucos segundos é normal: é o que mudou durante o buraco.
4. Force perdas: afaste a câmera do Wi-Fi (ou ligue um download pesado na mesma rede) por um
   ou dois minutos.
5. No terminal, cada perda corrigida aparece assim (nos números 1, 2, 4, 8…):
   `aurafetch[ponte] faltou quadro da câmera: 4 emendas, 1 quadros pela metade descartados`
6. Clique em **Parar** e em **Ver ao vivo** de novo, três vezes: o vídeo tem de voltar em todas.

## O que me mandar
- O texto da aba **Diag.** e as linhas `aurafetch[ponte]` do terminal (não trazem a senha).
- Se ficou cinza: quanto tempo durou e se havia linha de "emendas" naquele momento. Cinza sem
  essa linha quer dizer que a perda é de outro tipo.

## Limites
- O começo do vídeo, antes do primeiro quadro-chave, não tem imagem em que se apoiar.
- Câmera que usa quadros B, ou mais de uma referência por quadro, pode mostrar cor fraca em
  algumas perdas.
- Câmera H.265 que só entrega vídeo por UDP toca direto no player, sem a emenda.
