# Detecção de objetos — roteiro para validar ao vivo (Eder)

A detecção já foi conferida com o modelo real numa foto de referência e em imagens
sintéticas (testes `tests/deteccao_referencia.rs`). Falta só a câmera de verdade, que precisa
da sua senha do RTSP — por isso este passo é seu. Nenhum quadro sai do computador.

## Antes
1. `sha256sum ~/.local/share/aurafetch/modelos/yolox_tiny.onnx` deve dar
   `427cc366d34e27ff7a03e2899b5e3671425c262ea2291f88bb942bc1cc70b0f7`.
2. `rpm -q onnxruntime` deve mostrar o pacote instalado.
3. Compile e abra o app deste worktree:

```bash
cd ~/Documentos/GitHub/AuraFetch-deteccao/desktop/rust && cargo run --release
```

## Na tela RTSP
1. Cole o endereço da câmera (com a sua senha) e clique em **Ver ao vivo**. Espere o vídeo.
2. Abra a aba **Detecção** e ligue. A barra de status deve mostrar quadros por segundo,
   o tempo por quadro (esperado: 20–60 ms) e a CPU (esperado: cerca de 4 núcleos).
3. Passe na frente da câmera: deve aparecer uma caixa **pessoa** em volta de você, em até
   1 segundo, com a caixa acompanhando o movimento.
4. Câmera dupla (1920×2160): passe em cada lente. A caixa deve aparecer na metade certa e
   nunca atravessar a linha do meio.
5. Desenhe uma zona (**Desenhar zona**, cliques nos cantos, duplo clique fecha). Entre nela:
   deve entrar um alerta no histórico com miniatura. Saia e entre de novo: confira se não
   gera alerta repetido a cada quadro.
6. Deixe 5 minutos ligado e veja se a CPU fica estável e o vídeo não atrasa.

## O que me mandar se algo falhar
- O texto da barra de status e a mensagem de erro (sem o endereço com senha).
- Se uma pessoa não foi marcada: a hora, a distância aproximada e a iluminação.
- Não mande fotos da câmera no chat se não quiser; a descrição basta.

## Recusa do modelo (opcional)
Copie qualquer outro arquivo por cima do modelo (faça backup antes) e ligue a detecção: o
app deve dizer que o arquivo não é o YOLOX-tiny esperado e não carregar nada. Depois restaure
o backup.
