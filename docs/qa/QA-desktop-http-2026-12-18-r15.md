# QA desktop: cliente HTTP e Runner, rodada 15 (fechamento, 2026-12-18)

Teste às cegas pelo MCP `ui_*` (127.0.0.1:7360). O app (PID 1043302, release) já estava rodando e não foi reiniciado. Usei só um servidor HTTP/WS meu em 127.0.0.1:47350, encerrado no fim.
Scripts, evidências e exports estão em `/tmp/claude-1000/s/589858393844/scratchpad/r15/`, e o log das chamadas em `scratchpad/r15-steps.log`.

## Veredito
**Pronto para uso pessoal diário, com 1 ressalva ALTA no GraphQL.**
Todos os 3 MÉDIO e os BAIXO da r14 foram corrigidos. As 17 ferramentas passaram no caminho feliz e na entrada hostil. Não houve panic nem travamento, e a janela abriu centralizada.
O que impede um "aprovado sem ressalvas":
1. **ALTO:** o editor da query GraphQL fica com 17 px na janela padrão e 0 px em 760×640, então não dá para ver nem editar a query.
2. **MÉDIO:** o Parar do Runner num passo lento espera até o fim do prazo de 30 s, e o resultado sai como "Parou na falha" em vez de "Parado".

O resto do cliente HTTP (REST, WS, Runner, import e export) está sólido para o dia a dia.

## Regressão (r14)
| # | Achado r14 | r15 | Observação |
|---|---|---|---|
| M | Exportar e reimportar duplica os passos | **Corrigido** | 3 voltas (ws1→ws2→ws3): 1× `passo Login`, 0× "Convertido dos", `scriptsConvertidos: true`. O tamanho só cresce pelo "(2)" do nome. Arquivos com 0600 |
| M | Nome repetido sem como usar | **Corrigido** | "é ambíguo… diga qual, como "Login [2]"". `Login [2]` e `Fluxo / Login [2]` rodam. O combo lista `Login [1]` e `Login [2]`, e os dois inseridos rodam |
| M | Rodar ignorado em silêncio com outro Runner | **Corrigido** | "Já há um Runner rodando em "Fluxo": pare ou espere ele terminar." |
| M | Combo cobre o Relatório em 760 px | **Corrigido** | Combo em x 430–597 e Relatório a partir de 605. `lblRunner` com largura de 423 px, numa linha própria |
| B | 4xx/5xx sem `espera` contam ok | **Corrigido** | ✖ e "⚠ status 500 sem "espera status": conta como falha (escreva …)" |
| B | `existe` com null | **Corrigido** | ✔ "(veio null)" |
| B | `definir` fora de passo some do relatório | **Corrigido** | "→ fora = 1 (Globais, definir)" |
| B | `$..` aceito em silêncio | **Corrigido** | "Linha 2: … a descida recursiva ($..) não é suportada…" |
| B | `# comentário` no fim da linha | **Corrigido** | `passo Perfil # com token` roda |
| B | Parar na falha sem contagem | **Corrigido** | "(2 passos não rodaram)" |
| B | Clique duplo para a execução | **Corrigido** | Continua "Rodando… 3/5" e termina 5/5 |
| B | Relatório exporta o de outra pasta | **Corrigido** | Complexa: "Não há relatório desta pasta para exportar: rode o Runner dela primeiro." |
| B | Caminho QA relativo ou vazio | **Corrigido** | "precisa ser absoluto…" e "Campo de QA vazio…" |
| B | `pm.response.text()` com include | **Corrigido** | Vira `espera corpo contém "token"` (7 de 10 linhas convertidas) |
| B | Faixa de aviso só para a pasta | **Corrigido** | A faixa cita "da pasta ou das requisições" |
| B | WS fechado por outro | **Corrigido** | WS1: "Desconectado: a requisição "WS2" conectou (uma conexão WebSocket por vez)." |
| B | Ligadura `!=` | **Corrigido** | `runner1200.png` mostra `!=` |
| B | RLO cru | **Corrigido** | `a<U+202E>b` |
| B | Sem progresso | **Corrigido** | "Rodando… 1/3" |
| B | WM_NORMAL_HINTS −599,−399 | Limitação conhecida (winit) | Não conta. A posição real é 1120,375 em 3440×1440, centralizada no início e no fim. O log diz "centralizada pelo tamanho da tela no X11 em 1120,338" (o rótulo "Canto" saiu) |

## Itens não testados na r14
- **Parar num passo lento (30 s):** veja o MÉDIO abaixo. A UI continua viva durante a espera: um GET em outra requisição volta 200 enquanto o Runner espera.
- **GraphQL de ponta a ponta:** o Postman `mode: graphql` vira o corpo GraphQL com query e variáveis. O servidor recebe `{"query":…,"variables":{"id":"7"}}` com `application/json`. `{{token}}` nas variáveis é substituído. Variáveis inválidas dão "✖ Não enviado" e "As variáveis do GraphQL não são JSON válido (linha 1, coluna 33).". Variáveis vazias são enviadas como `{}`. O cURL gerado está correto. O defeito é o layout (ALTO abaixo).
- **Temas:** o claro e o escuro se alternam pelo botão e pela paleta (`tema-b.png`, `tema-c.png`). O contraste está bom nos dois. Veja o BAIXO do rótulo cortado.
- **Tab:** **não deu para testar.** O `ui_key Tab` não mostra anel de foco (`taball.png`), e o `ui_type` no form não chega ao controle focado. Não dá para concluir nada pelo MCP. Precisa de um teste manual.

## ALTO

### [ALTO] O editor da query GraphQL fica colapsado (17 px na janela padrão, 0 px em 760×640)
- Onde: HTTP → requisição com corpo GraphQL → aba Body.
- Passos:
  1. Importar um Postman com body `graphql` (ou escolher GraphQL no combo de corpo).
  2. Abrir a aba Body com a janela em 1200×763 (o padrão) ou em 760×640.
- Esperado: o editor da query visível, com altura útil, acima de "Variáveis (JSON)".
- Obtido: `memCorpo` tem rect [431,276,744,**17**] em 1200×763. Aparece só uma barra vazia, e a query existente não é visível. Em 760×640 ele fica com altura **0**, e o rótulo "Variáveis (JSON)" sobrepõe o combo. Só em 1200×1000 sobe para 91 px. O JSON comum, na mesma janela, tem 135 px. A requisição envia certo, mas não dá para ler nem editar a query.
- Evidência: `r15/gql1200.png`, `r15/gql760.png`.

## MÉDIO

### [MÉDIO] O Parar num passo lento espera até o prazo de 30 s e registra "Parou na falha"
- Onde: aba Runner, com um passo que não responde.
- Passos:
  1. Escrever `passo Login / passo Lento30 / passo Perfil` (o servidor demora 30 s).
  2. Rodar e clicar em Parar depois de 2,5 s.
- Esperado: parar em até 1 ou 2 s, como o Cancelar da tela de requisição (que libera na hora), com "■ Parado".
- Obtido: o rótulo mostra "Parando (depois do passo em andamento)…", então há retorno. Mas o botão só volta para Rodar **27,5 s** depois. O resultado é "✖ Parou na falha: 1 de 2 passos ok… (1 passo não rodou)" e "✖ Lento30 — Sem resposta em 30 s". A parada do usuário vira falha de timeout no relatório. Um segundo clique não faz nada. A nota já descreve que o Parar age depois do passo em andamento. O problema está na espera longa e no rótulo errado.
- Evidência: `r15/parar-lento.png` e `r15-steps.log` (09:17:32 e 09:21:03).

## BAIXO
- **"Tema esc…" cortado** no botão do cabeçalho em 1200 px, no tema claro (`tema-c-runner.png`). No escuro aparece inteiro: "Tema claro".
- **JSON ↔ YAML com aninhamento profundo:** "✖ JSON inválido na linha 1, coluna 128: recursion limit exceeded". O final está em inglês.
- **Erro do WS em inglês:** "A conexão caiu: WebSocket protocol error: Connection reset without closing handshake." A queda foi provocada pelo meu servidor, que não trata quadros maiores que 64 KB. Só a mensagem é o problema.
- **`ws://` com o método GET** dá "URL inválida: use http:// ou https://". Seria melhor sugerir "escolha WS no método".
- **Variáveis GraphQL `[1,2]`** são aceitas e enviadas como array. A especificação pede um objeto.
- **Senha sem nenhum grupo marcado** escreve "aylis: Escolha ao menos um tipo de caractere." no stderr. A UI mostra a mensagem certa.
- **RSS:** 79 MB com 32 s de uptime e 196 MB aos 11 min. Com 8 envios seguidos de /big (5,7 MB), estabilizou em **240 MB**, sem crescer depois. Não é vazamento, mas fica acima da faixa da nota (133 a 141 MB). Talvez o corpo grande fique retido (no histórico ou em cópias).

## Smoke de fechamento (17 ferramentas)
A navegação passou em todas: Ctrl+1 a Ctrl+9 abrem a ferramenta certa, e as 17 entradas da paleta Ctrl+K abrem a ferramenta e a aba certas. Ctrl+0 não faz nada.

| Ferramenta | Caminho feliz | Entrada hostil |
|---|---|---|
| Diagram | Pasta de teste: "3 arquivos, 0 dependências" | Pasta inexistente com ✨: "a pasta não existe" (o caminho aparece truncado) |
| Ingest | "3 arquivos · 87 tokens" | Vazio: "Informe o caminho da pasta." |
| RTSP | Porta fechada: "conexão recusada" | URL com espaço e emoji: "não pode ter espaços…" |
| Rede | Porta 47350 aberta, e o DNS de localhost certo | Porta 99999 dá "fora do intervalo". Host com espaço e emoji dá "Host inválido" |
| Codificar | Base64 de "ação 🚀" certo | "@@@" na decodificação: "o caractere "@" (posição 1)…" |
| Hash | MD5/SHA de "abc" certos | 200 000 caracteres: instantâneo |
| JSON ↔ YAML | JSON → YAML com ç e null | JSON truncado: linha e coluna. Com 5000 níveis, veja o BAIXO |
| Diff | +1/−1 com emoji | Os dois vazios: "Textos iguais" |
| Regex | 3 ocorrências, troca `<$1>` | `(a+)+$[`: "colchete aberto sem fechar" com um ^ |
| UUID | 3 v4 | −5 vira 1 e 10⁹ vira 1000 |
| Senha | 20 caracteres, "muito forte" | Nenhum grupo: mensagem. Tamanho 0 vira 4 |
| QR e códigos | 2 válidos (URL com acento e emoji) | EAN-13 "abc": 1 com erro |
| CPF / CNPJ | Gerado e válido | 111…, 123, 💥: motivos claros. O CNPJ válido é reconhecido |
| JWT | HS256 "Assinatura confere" e as datas | `a.b.c💥`: "não é Base64 URL válido" |
| Cron | Descrição e próximas datas corretas (sexta 09:30) | Minuto 99: "vai de 0 a 59" |
| ZPL / DPL | Modelo com 11 elementos | Coordenadas negativas ou enormes e emoji: renderiza sem travar |
| HTTP | /big 5,7 MB em 55 ms, redirect, binário, PNG, HTML sem execução, 500 com ✖, query com acento codificada, Cancelar /slow, WS com eco e emoji | URL vazia, ftp com espaço, porta recusada: todas com mensagens claras |

## Robustez
- **Panics:** 0 no `aurafetch-qa15.log` no início e no fim. Ele tem 5 linhas: as 4 do fallback Wayland → X11 e a do stderr da Senha.
- **Janela:** 0x600004, origem 1120,375 em 3440×1440, centralizada no início e no fim. As dicas −599,−399 são a limitação do winit.
- **RSS:** 79 416 KB no início, 196 056 KB aos 11 min e 240 048 KB no fim (12 min 15 s), estável depois de 8× /big.
- Nenhum travamento. A UI respondeu durante o Runner lento.

## Não testado
- Navegação por Tab e anel de foco (o MCP não permite verificar). Precisa de um teste manual.
- CA do sistema, `SSL_CERT_FILE` e wss com TLS (exigiriam reiniciar o app ou mexer no sistema).
- Impressão ZPL numa impressora de rede, câmera RTSP real, Ping ICMP real e "Meu IP" (rede externa).
- Uma coleção real do Postman.

## Sugestões de UX
- Dar ao editor da query GraphQL uma altura mínima (cerca de 120 px) ou um splitter com as variáveis.
- Fazer o Parar do Runner abortar o passo em andamento, como o Cancelar, e registrar "■ Parado pelo usuário".
- Mostrar só o ícone no botão de tema quando faltar espaço.
- Quando a URL começar com `ws://`/`wss://`, trocar o método para WS automaticamente.
