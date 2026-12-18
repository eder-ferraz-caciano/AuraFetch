# Desempenho: AuraFetch React (refactor/web) x AuraFetch desktop em Rust (Aylis)

Medido em 2026-12-18, Fedora 45, na mesma máquina.

- **React:** build de produção (`vite preview`) no navegador embutido, commit `e4be14d`.
- **Rust:** cópia de `desktop/` do commit `962898c` (branch `feat/desktop-aylis`), compilada em `--release` numa pasta à parte. O repositório não foi alterado. O teste `tests/desempenho.rs` existe só nessa cópia; ele usa o modo sem janela do Aylis (`Headless`), em 1280x800.

## O que se compara

As duas versões não têm as mesmas telas:

- A versão em Rust tem as 8 categorias de ferramentas (Diagram, Ingest, RTSP, Rede, Texto e dados, Geradores, Validação, Etiquetas). **Não tem o cliente HTTP** (coleções, requisições, Runner).
- A versão React tem o cliente HTTP e 16 ferramentas Dev Tools.

O ponto comum é **abrir e trocar de tela de ferramenta**. A troca entre requisições do cliente HTTP só existe no React.

## Resultados

| Medida | React (navegador) | Rust (Aylis, sem janela) |
|---|---|---|
| Abrir o app até a primeira tela | ~120 ms com o bundle em cache; ~1,2 s no servidor de dev (teste às cegas) | 29 ms mediana, 42 ms média (app + primeiro quadro) |
| Trocar de tela de ferramenta, 1ª vez | 4,3 ms mediana, 27 ms p95 | 51 ms mediana, 106 ms p95 (lógica + quadro) |
| Trocar de tela de ferramenta, de novo: só lógica | — | 0,04 ms |
| Trocar de tela de ferramenta, de novo: até a tela pronta | 1,8 ms mediana, 3,7 ms p95 (DOM + layout, sem pintura) | 19 ms mediana, 20,5 ms p95 (lógica + quadro rasterizado na CPU) |
| Trocar de requisição no cliente HTTP | 3,5 ms mediana, 6,8 ms p95 | não existe |
| Resposta de 1 MB | 31 ms de bloqueio máximo (teste às cegas) | não existe |
| Tamanho | 1,3 MB de JS (411 KB gzip no bundle principal); no desktop soma o WebView do sistema | binário de 68 MB |
| Memória | 8,8 MB de heap JS (sem contar o WebView) | não medida |

## Como ler

- **A lógica é muito mais rápida no Rust:** a troca de tela leva 0,04 ms, contra cerca de 2 ms do React só para atualizar o DOM.
- **Os 19 ms do Rust incluem pintar o quadro inteiro de 1280x800 na CPU,** porque o modo sem janela não usa GPU. No React a pintura não entra na medida: a aba estava oculta e o navegador desenha com GPU. Por isso "tela pronta" não é igual nas duas colunas. No app com janela, o Aylis pinta com GPU (skia-gpu), e o tempo real deve ficar abaixo desses 19 ms.
- **A primeira abertura de cada tela é mais cara no Rust** (51 ms mediana), porque monta os componentes na primeira visita. No React o bundle já está carregado, e as ferramentas são componentes leves.
- **Nas duas versões, a interação fica bem abaixo dos 100 ms** em que o atraso começa a ser percebido. O único pico acima disso é a primeira visita a uma tela pesada no Rust (106 ms p95).

## Limites da medição

- Não houve medição com a janela real do Aylis, nem de memória do processo Rust: abriria uma janela na tela do usuário enquanto outra sessão trabalha nele.
- Não houve medição do app Tauri (WebView2/WebKitGTK): o webkit2gtk não está instalado aqui.
- O React foi medido com a aba oculta, sem `requestAnimationFrame`. O tempo é do clique até o DOM pronto e o layout calculado.
