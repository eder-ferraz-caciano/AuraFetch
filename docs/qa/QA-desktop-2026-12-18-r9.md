# QA desktop AuraFetch — rodada 9 (2026-12-18)

App já em execução (build release, PID 516740), dirigido pelo MCP de QA (`ui_*`) em 127.0.0.1:7360. Não reiniciei, não recompilei e não editei o projeto.
Log de passos: `/tmp/claude-1000/s/589858393844/scratchpad/r9-steps.log`. Scripts: `/tmp/claude-1000/s/589858393844/scratchpad/r9a.py` … `r9y.py`, e `s10.py` (layout).

- **Panics:** 0 no início e 0 no fim (`aurafetch-qa9.log` tem só 2 linhas do RTSP, "Informe o endereço da câmera…").
- **Navegação (Ctrl+1..8, Ctrl+K/Esc, trilho):** OK no início e no fim.
- **RSS:** 83,7 MB no início e 240,5 MB no fim, depois de várias entradas de 120 mil caracteres em todas as ferramentas e de vários ingest/diagram. Não houve travamento. Não verifiquei se a memória volta a cair.
- **Sem travamento nem queda.**

## 1. Regressão dos itens do r8

| Item do r8 | Situação | Observação |
|---|---|---|
| ALTO: Codificar Hex→Decodificar entra em pânico com acentos | **Corrigido** | `ação` → "✖ "ç" (posição 2) não é dígito hexadecimal (0-9, A-F)". `4ç` não fala mais em "número ímpar". Nenhum panic com 13 entradas hostis × 4 formatos. |
| ALTO: Regex em 760×640: ocorrências com altura 0 e sobreposição | **Corrigido** | Ocorrências e substituição lado a lado: 299×109 em 760×640 e 419×213 em 1000×700. O `edtTroca` fica acima, sem sobreposição. |
| MÉDIO: UPC-A fala como EAN-13 | **Corrigido** | "dígito verificador do UPC-A deveria ser 2" e "o UPC-A tem 12 dígitos (ou 11 sem o verificador), não 13/8". |
| MÉDIO: JSON↔YAML 170 px e divisor na borda | **Corrigido** | 304 \| 6 \| 296 em 760, e 424 \| 6 \| 416 em 1000. O divisor fica entre os editores. |
| BAIXO: Senha, setas da Quantidade não regeneram | **Corrigido** | ↑↑↓ + Tab → 4 senhas. |
| BAIXO: UUID vazio ao abrir e ao trocar a versão | **Corrigido** | Gera ao abrir e ao trocar v4/v7/v1. Quantidade 0 → 1. |
| BAIXO: mensagens de decodificação (Base64 "Ã", URL "%%%", Hex "0x") | **Corrigido** | Base64 cita "ç". URL: "✖ "%%%" não é um código %XX: depois do % vêm 2 dígitos hexadecimais". Hex aceita `0x41` → `A`. |
| BAIXO: Code 39 cita "É" em maiúscula | **Corrigido** | Cita "é". |
| BAIXO: Regex, grupo nomeado duplicado | **Corrigido** | "dois grupos com o mesmo nome (?<nome>)…", com marcação dupla. |
| BAIXO: plurais "1 elementos" / "1 válidos" | **Corrigido** | "1 elemento" e "1 válido, 0 com erro". |
| BAIXO: modelo DPL `007891234567890` | **Corrigido** | Os dois modelos têm `7891234567890`. |
| BAIXO: Códigos com Salvar habilitado sem conteúdo | **Corrigido** | Com a lista vazia ou 0 válidos, Salvar e Salvar lote ficam desabilitados. |
| (r7) Etiquetas apertadas em 760×640 | **Parcial** | `svgPrevia` passou para 190 px, mas o `memCodigo` caiu para **150 px** (era 199). |
| (r5) Chave duplicada aninhada em YAML | **Corrigido** | `- [1, {b: 2, b: 3}]` → "⚠ YAML válido, mas com chave repetida (b)". |

## 2. Validação das auditorias

### Unicode hostil
Testei 21 campos: Codificar, Hash (texto e salt), JSON/YAML, Diff, Regex (padrão, texto e troca), Códigos, CPF/CNPJ, JWT (token e segredo), Cron, Etiquetas (código e impressora), Rede (host e porta), RTSP (URL e porta ONVIF), Ingest e Diagram (caminho). Em cada um entraram: acentos, emoji, família com ZWJ, `\0 \x01 \x07 ESC[31m DEL`, RLO/PDF, hebraico/árabe, 250 combinantes, zalgo, BOM/ZWSP/ZWJ, CR/LF/TAB, U+D7FF/U+10FFFF, vazio e 120 mil caracteres (`ação🙂\n`×20000). Também ping, porta, DNS, RTSP, ingest e diagram com caminhos e hosts hostis.
**Resultado:** 0 panics e nenhuma operação acima de 0,1 s no `ui_set`. A auditoria está validada.

### Retângulos (760×640 e 1000×700, todas as abas)
Não houve sobreposição entre irmãos nem controle fora da janela. Também não encontrei Memo, Edit, Label ou Button com altura < 16 ou largura < 40. A única pendência é a largura do `memCodigo` em Etiquetas (150 px, veja a tabela).

### Checklist de consistência

| Ferramenta | Gera ao abrir | Regenera ao mudar opção | Copiar/Salvar sem conteúdo | Plurais | Mensagem cita o valor |
|---|---|---|---|---|---|
| Codificar | ok | ok | ok (desabilitado) | ok | ok |
| Hash | ok | ok (salt) | habilitado com texto vazio (hash do vazio é válido) | — | — |
| JSON↔YAML | ok | ok | ok | — | sem dica com entrada vazia (rótulo em branco) |
| Diff | ok | ok (espaços) | ok | ok | — |
| Regex | ok | ok (flags) | — | ok | ok |
| Senha | ok | ok | ok | — | — |
| UUID | ok | ok | ok | — | — |
| Códigos | ok | ok | ok | ok | ok |
| CPF/CNPJ | ok | — | ok | ok | ok |
| JWT | ok | — | ok | — | erro em inglês (bug B3) |
| Cron | ok | — | **Copiar habilitado com expressão inválida** (B2) | ok | ok |
| Etiquetas | ok | **Tamanho não altera o código** (M1) | **Imprimir/Labelary habilitados com código vazio** (B1) | ok | ok |
| Ingest | — | — | **Copiar/Salvar habilitados com pasta vazia** (B5) | ok | ok |
| RTSP | — | — | Salvar habilitado com URL vazia, sem resposta (B6) | — | porta ONVIF inválida ignorada (B7) |
| Rede | — | — | — | — | ok ("-1" chamado de "não é um número", B8) |

## 3. Bugs

### [MÉDIO] Etiquetas: mudar o Tamanho não muda o código (^PW/^LL)
- **Onde:** Etiquetas → ZPL/DPL.
- **Passos:** 1. Zebra (ZPL), Inserir modelo (10 × 5 cm → `^PW800 ^LL400`). 2. Troque o Tamanho para 5 × 2,5 cm ou 10 × 15 cm.
- **Esperado:** pela checklist, o código é regenerado ao mudar uma opção (ajustar `^PW/^LL`, ou pelo menos avisar).
- **Obtido:** o código continua com `^PW800 ^LL400`, sem aviso. O tamanho só vale ao clicar Inserir modelo de novo (aí vira `^PW400 ^LL200`), e isso descarta as edições.
- **Evidência:** `r9x.py`, `r9y.py`.

### [MÉDIO] Ingest: o resumo conta o arquivo excluído
- **Passos:** Ingest em `/tmp/claude-1000/s/589858393844/scratchpad/qa-grande` (`grande.txt` com 2,7 MB e `nome com espaço 🙂.ts`).
- **Obtido:** o rótulo e o texto dizem "1 arquivo · 42 tokens · 1 só na árvore". O resumo diz "**2 arquivos** de texto, cerca de 42 tokens", e a tabela mostra `.` com 2 arquivos e 15001 linhas, e lista `grande.txt` em "Maiores arquivos".
- **Esperado:** os mesmos números nos dois, ou o resumo separar os arquivos incluídos dos que ficaram só na árvore.
- **Evidência:** `r9m.py`.

### [BAIXO] B1: Etiquetas, Imprimir e Labelary habilitados com código vazio
- Com o código vazio ("0 elementos"), os dois botões ficam habilitados. Imprimir responde "✖ Não há código para imprimir." Isso contraria a checklist "desabilitado sem conteúdo".

### [BAIXO] B2: Cron, Copiar habilitado com expressão inválida
- `61 * * * *` → "✖ Valor fora da faixa no minuto: 61…", a lista de próximas fica vazia e Copiar continua habilitado.

### [BAIXO] B3: JWT, Assinar com payload vazio dá erro em inglês
- Com o segredo preenchido e o token vazio, Assinar → "✖ Não assinou: Payload não é JSON válido: **EOF while parsing a value at line 1 column 0**". Com o segredo vazio, aparece "Não assinou: **I**nforme…" (maiúscula no meio da frase).

### [BAIXO] B4: Etiquetas aceita qualquer texto como "1 elemento"
- `ação` ou `olá mundo` em ZPL ou DPL → "1 elemento" (item `? ação`), sem aviso de que não é ZPL. `^FO10,10^FDação^FS` sem `^A` também vira "?", embora seja ZPL válido com a fonte padrão.

### [BAIXO] B5: Ingest com pasta vazia
- "0 arquivos · **6 tokens**". O resumo vem com a tabela e "Maiores arquivos" vazios. Copiar e Salvar ficam habilitados. Sugestão: "A pasta não tem arquivos de texto".

### [BAIXO] B6: RTSP, Salvar e PTZ sem URL não fazem nada
- Salvar com a URL vazia, ou PTZ ↑ sem URL: nenhuma mensagem no diagnóstico e nenhum toast.

### [BAIXO] B7: RTSP, porta ONVIF inválida é ignorada em silêncio
- Porta ONVIF `abc` → Descobrir varre 80/8080/5000/8000 sem dizer que `abc` foi ignorado.

### [BAIXO] B8: mensagens de rede e RTSP
- Porta `-1` → "não é um número". O certo seria "fora do intervalo".
- RTSP sem resposta → "A câmera não respondeu: **Resource temporarily unavailable (os error 11)**", em inglês.
- Usuário com acento aparece codificado (`usu%C3%A1rio:***@`) e o caminho aparece cru (`/ação`).
- `rtsp://` → "✖ Host inválido: " termina sem o valor.
- `ação.localhost` → "Host inválido" (IDN não suportado).

### [BAIXO] B9: RTSP, escolher de novo a câmera salva não preenche a URL
- **Passos:** 1. Salve `rtsp://qa:…@127.0.0.1:47124/c` (o combo passa a mostrar a câmera). 2. Apague a URL. 3. Escolha a mesma câmera no combo. 4. Testar.
- **Obtido:** a URL continua vazia, e Testar pede "Informe o endereço… **ou escolha uma salva**", com uma salva já escolhida. Provável causa: o evento de mudança não dispara quando o índice é o mesmo.

### [BAIXO] B10: Etiquetas em 760×640
- `memCodigo` com 150 px de largura (era 199 no r8).

### Observação (sem severidade)
- Caracteres de controle e RLO (U+202E) entram nas mensagens sem escape (ex.: "✖ Host inválido: \x00", "Não abri …/ç🙂‮: a pasta não existe"). O RLO inverte visualmente o resto da frase.

## Não testado
- Diálogos nativos (Escolher pasta, Salvar texto/resumo/foto, Arquivo do Hash), porque abrem a janela do sistema.
- Vídeo ao vivo e PTZ com uma câmera real. Só testei localhost (porta fechada e porta que aceita sem responder).
- "Meu IP" e DNS externo, porque consultam serviços fora do localhost.
- Conteúdo da prévia SVG das Etiquetas e o Labelary (externo).
- Clique em nós do grafo do Diagram (`ui_items` vazio no NodeGraph). Conferi só `nodes` e `cables` via `ui_get`: 3 pastas e 2 ligações, coerentes com as 4 dependências.
- Se a memória (240 MB) é liberada depois de limpar os campos.

## Sugestões de UX
- Etiquetas: ao trocar o Tamanho, oferecer "Aplicar ao código" (mudar `^PW/^LL`) em vez de exigir um novo modelo.
- Escapar caracteres de controle e bidi (`‮`) nas mensagens de erro.
- JSON↔YAML: mostrar uma dica quando a entrada está vazia, como o Cron faz.
- Ingest/Diagram: estado vazio explícito para uma pasta sem arquivos de texto.
