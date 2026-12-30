# QA desktop AuraFetch, rodada 8 (2026-12-17)

- **Build:** release, PID 489355 (`aura_fetch`). Acesso pelo servidor MCP de QA (127.0.0.1:7360). O app não foi parado, reiniciado nem recompilado.
- **Log de passos:** `/tmp/claude-1000/s/589858393844/scratchpad/r8-steps.log` (~18 mil linhas). Scripts: `s1.py`–`s22.py`, `q8.py`, `tr.py` na mesma pasta.
- **Log do app:** `/tmp/claude-1000/s/589858393844/scratchpad/aurafetch-qa8.log` registra **2 panics** recuperados (ver o bug ALTO). O processo continuou vivo e respondendo.
- **Limitação:** sem captura de tela. O layout foi avaliado pelos retângulos do `ui_tree`, sempre com a aba visível.

## Regressão do r7

| Item do r7 | Situação | Observação |
|---|---|---|
| ALTO: JWT, payload com largura 0 em 760×640 | **Corrigido** | Em 760×640, o cabeçalho (298) e as datas (300) ficam lado a lado, e o payload fica embaixo com 606×139. O conteúdo (`João 🙂`) aparece. |
| MÉDIO: trocar ZPL↔DPL não convertia | **Corrigido** | Modelo ZPL com o texto editado para `Açaí 1` → DPL: "✔ Convertido de ZPL para DPL (13 elementos) · ⚠ 1 QR Code ficou de fora…". A edição é preservada. De volta para ZPL, "Convertido de DPL para ZPL (11 elementos)", com a edição e sem o QR (já avisado). Colar ZPL com DPL selecionado mostra "⚠ O código está em ZPL, não em DPL…". |
| MÉDIO: Code 128 aceitava caracteres que não codifica | **Corrigido** | `é`, `|`, `ç` e `🙂` digitados um a um, em ZPL e em DPL: "✖ O código de barras (Code 128) aceita só letras sem acento…: "é" não entra." O código fica com o último valor válido. O TAB continua descartado em silêncio (aceitável). |
| MÉDIO: rótulos com largura ~0 em 760×640 | **Corrigido** | `lblTotal` (Regex), `lblInfo` (Codificar) e `lblForca` (Senha) têm 606 px. |
| BAIXO: `edtDado` editável sem elemento de dado | **Corrigido** | Desabilitado para Linha, Largura, Início e sem seleção depois da conversão. |
| BAIXO: Enter na impressora não imprimia | **Corrigido** | Enter em `edtImpressora` → "✖ A impressora 127.0.0.1:1 não respondeu: conexão recusada". |
| BAIXO: eco da linha no CPF/CNPJ | **Corrigido** | Ecoa `ção`, `ab.c-1`, `🙂`, e trunca 300 dígitos com "… (300 caracteres)". |
| BAIXO: Imprimir em inglês | **Corrigido** | Mensagem em português (acima). |
| BAIXO: Regex `a{2,1}` | **Corrigido** | "o mínimo é maior que o máximo", com marcação. `[z-a]` e `(` também têm mensagens específicas. |
| BAIXO: Cron `0 0 31 2 *` | **Corrigido** | "⚠ Nunca executa: nenhuma data combina nos próximos 5 anos (…)". |
| BAIXO: Etiquetas apertadas em 760×640 | **Parcial** | `nbxPasso` agora tem 74 px. A prévia (`svgPrevia`) tem só 121 px de largura, e o `memCodigo` tem 199 px. |
| Senha ao abrir a aba e ao remarcar grupos | **Corrigido** | Ao abrir a aba, a lista já vem preenchida. Desmarcar os 4 grupos mostra "✖ Marque ao menos um grupo" e desabilita Gerar. Remarcar cada grupo regenera. **Novo problema:** veja "Quantidade com setas". |
| (r5) Chave duplicada em YAML de fluxo | **Parcial** | `{"a":1,"a":2}` agora avisa (YAML→JSON e JSON→YAML). Aninhada, `- [1, {b: 2, b: 3}]`, ainda dá `"b": 3` com "✔ YAML válido". |

## Robustez

- **Navegação:** Ctrl+1…8, a sequência 3, 1, 8, Ctrl+K com Esc e os 8 itens do menu lateral passaram no **início** e no **fim**. O fim foi depois dos 2 panics no Codificar, dos erros no Cron, no Regex, no YAML, na impressora e no Códigos, e dos redimensionamentos.
- **Paleta (Ctrl+K):** `etiq` encontra "ZPL / DPL", `ção` encontra CPF/CNPJ, e `zzzz🙂` dá lista vazia sem erro.
- **RSS:** 80,9 MB no início e 124,9 MB no fim.
- **Layout:** em 760×640 e 1000×700, nenhum controle visível sai da janela. As sobreposições e as áreas estreitas estão listadas abaixo.

## Bugs novos

### [ALTO] Codificar: Hexadecimal → Decodificar entra em pânico com acentos e fica sem mensagem de erro
- **Onde:** Texto e dados → Codificar, formato Hexadecimal, sentido Decodificar.
- **Passos:** 1. Escolha Hexadecimal e Decodificar. 2. Digite `ação` (o mesmo vale para `ação 🙂 <&>"'` colado).
- **Esperado:** "✖ "aç" não é hexadecimal" ou similar.
- **Obtido:** a saída fica vazia e o rótulo mostra "0 → 0 caracteres", como se tudo estivesse certo. O log do app registra `panicked at src/modulos/texto/codificar.rs:107:38: end byte index 2 is not a char boundary; it is inside 'ç'` (2 vezes). O app sobreviveu, mas houve pânico na thread principal. Além disso, `4ç` recebe "número ímpar de dígitos", porque a contagem é feita em bytes e não em caracteres.
- **Evidência:** `aurafetch-qa8.log`, `s15.py`, `s17.py`.
- **Provável causa:** `desktop/rust/src/modulos/texto/codificar.rs:101-107` (`decodificar_hex` faz `texto.len() % 2` e `&texto[i..i + 2]` em bytes, sem checar `is_char_boundary` nem validar se é ASCII antes).

### [ALTO] Regex em 760×640: lista de ocorrências com altura 0 e substituição sobre o campo de troca
- **Passos:** 1. Janela em 760×640. 2. Ctrl+5, aba Regex. 3. Padrão `a(\d)`, texto `a1 a2 a3 ação`.
- **Obtido:** `memOcorrencias` com rect `[121, 538, 606, 0]`, ou seja, **altura 0**. O rótulo diz "3 ocorrência(s)", mas a lista não aparece. `memSubstituido` (`[121, 487, 606, 120]`) cobre o `pnlTroca`/`edtTroca` (`[121, 486, 606, 44]`). Em 1000×700, as ocorrências ficam com só 45 px (cerca de 2 linhas) e o resultado da substituição fica abaixo delas.
- **Esperado:** ocorrências visíveis no tamanho mínimo e campos sem sobreposição.
- **Evidência:** `s10.py`, `s11.py`, `s12.py`.

### [MÉDIO] Códigos: UPC-A valida e fala como EAN-13
- **Passos:** Gerar → Códigos, formato UPC-A, com as linhas `036000291452`, `03600029145`, `036000291453` e `0360002914520`.
- **Obtido:** as duas primeiras passam. A terceira recebe "o dígito verificador do **EAN-13** deveria ser 2". A quarta (13 dígitos) recebe "o EAN-13 tem 13 dígitos (ou 12 sem o verificador)", rejeitando justamente o tamanho que a mensagem anuncia. `12345670` também recebe a mensagem do EAN-13.
- **Esperado:** "o UPC-A tem 12 dígitos (ou 11 sem o verificador)" e "dígito verificador do UPC-A…".

### [MÉDIO] JSON ↔ YAML em 760×640: entrada com 170 px e divisor na borda
- `memEntrada` `[121, 186, 170, 421]`, `memSaida` `[291, 186, 430, 421]`, e o `splDivisao` em x=721, à direita da saída, não entre os dois editores. A saída mantém 430 px fixos, e a entrada fica com o resto. Em 1000×700, 410/430, o que é aceitável, mas o divisor continua na borda direita.

### [BAIXO] Senha: mudar a Quantidade pelas setas não regenera
- **Passos:** Quantidade 3 (com 3 senhas na lista). Seta para cima (4), seta para cima (5), seta para baixo (4), Tab.
- **Obtido:** a lista continua com 3 senhas. Digitar o número regenera, e as setas no Tamanho também regeneram (13 caracteres). Só com Gerar a lista passa a ter 4.

### [BAIXO] UUID: lista vazia ao abrir e ao trocar a versão
- Ao abrir a aba e ao trocar v4/v7/v1, a lista continua vazia até clicar em Gerar. Os checkboxes reformatam uma lista que já existe. Fica inconsistente com a Senha, que agora gera sozinha.

### [BAIXO] Codificar: mensagens de erro de decodificação
- Base64 de `ação…`: "o caractere "**Ã**" (posição 2) não existe em Base64". O caractere digitado é `ç`. O texto foi interpretado byte a byte como Latin-1.
- URL `%%%zz`: "✖ %%% não é hexadecimal", que é uma frase estranha. Hex `0x41`: o prefixo `0x` é recusado sem uma dica.

### [BAIXO] Outros
- **Code 39:** o erro de `ABC-é` diz "não tem o caractere 'É'", em maiúscula, diferente do que foi digitado.
- **Regex:** grupo nomeado duplicado `(?<x>a)(?<x>b)` mostra só "sintaxe inválida" (a marcação ajuda, mas a mensagem é genérica).
- **Plural:** "1 elementos" (Etiquetas) e "1 válidos" (Códigos).
- **Etiquetas, modelo DPL:** o código de barras do modelo é `007891234567890`, e o do ZPL é `7891234567890`. A conversão ZPL→DPL gera `7891234567890`. É uma inconsistência entre os modelos.
- **Códigos:** com a lista vazia, ou com 0 válidos (EAN-13), o botão Salvar continua habilitado. Não cliquei para não abrir o diálogo nativo.

## Verificado sem problemas
- Conversão ZPL↔DPL com edição acentuada, ida e volta repetida, e código vazio (0 elementos).
- Senha: limites de tamanho (0, −5 → 4, 999 → 256), quantidade (0 → 1, 1000 → 100) e "sem ambíguos".
- Codificar: Base64, Base64 URL, URL e Hex na codificação com acentos e emoji. Inverter.
- Diff: troca de linha, emoji e "Ignorar espaços no fim" (só o fim, conforme o rótulo). Hash com salt (MD5 confere com `ação`+`sal🙂`).
- Cron: `*/0`, 60, dia da semana 8, com mensagens claras.

## Não testado
- Aparência visual real (sem captura), impressão real, diálogos nativos (Salvar, Escolher pasta, Arquivo do Hash), câmera RTSP, redimensionamento real pelo compositor (usei `ui_set`), Ingest/Diagram/Rede nesta rodada (só a navegação).

## Sugestões de UX
- Validar o hexadecimal por caractere antes de fatiar e mostrar o caractere original nos erros.
- Regex no tamanho mínimo: pôr o resultado da substituição numa aba ou num divisor junto das ocorrências.
- Gerar UUIDs automaticamente como na Senha, e regenerar também com as setas da Quantidade.
- Pôr o divisor do JSON ↔ YAML entre os editores e dividir 50/50.
