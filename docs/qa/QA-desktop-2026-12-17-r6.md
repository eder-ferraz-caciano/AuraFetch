# QA desktop AuraFetch, rodada 6 (2026-12-17)

- **Build:** release, PID 435981. Acesso pelo servidor MCP de QA em 127.0.0.1:7360. O app não foi reiniciado.
- **Log de passos:** `/tmp/claude-1000/s/589858393844/scratchpad/r6-steps.log` (cerca de 6.500 linhas).
- **Log do app:** `aurafetch-qa6.log`. Não há panic nem erro no log.
- **Estabilidade:** nenhum travamento ou queda durante a sessão.
- **Limitação:** o servidor não oferece captura de tela. Por isso, a análise de layout se baseia nos retângulos do `ui_tree`.

## Regressão do r5

| Item do r5 | Situação | Observação |
|---|---|---|
| MÉDIO: Ingest e Diagram mantinham o resultado anterior depois de um erro | **Corrigido** | Com `/nao/existe`, caminho vazio, `/root`, `~` ou um arquivo, a tela é limpa: `memTexto` e `memResumo` ficam vazios, Copiar fica desabilitado e o `grfDiagrama` é ocultado. |
| MÉDIO: ZPL, dado do QR Code cru | **Corrigido** | Agora sai `^FH^FDQA,Q_5EXZ_7Eç^FS`. O texto e o Code 128 também são escapados com `_5E` e `_7E`. |
| MÉDIO: DPL, CR/LF injeta comandos | **Corrigido** | `Ação\r\nE\x02L` vira `Ação  E L`: os caracteres de controle são trocados por espaço. |
| MÉDIO: Etiquetas, situação invisível com 1000 px ou menos | **Não corrigido (provável)** | Com 1000×700, o `lblSituacao` fica em x=991 com largura 76, ou seja, passa da janela. A janela aceita 640×480, e nesse tamanho os controles continuam com os mesmos retângulos (x até 991), fora da área visível. Sem captura de tela, não confirmei visualmente. |
| MÉDIO: JSON, números grandes | **Parcial** | Formatar e Minificar preservam o literal (`12345678901234567890123` e `1.0e2`). **JSON → YAML** ainda gera `1.2345678901234568e22` com "✔ JSON válido". **YAML → JSON** recusa um YAML válido (`n: 12345678901234567890123`) com "YAML inválido … JSON number out of range". |
| BAIXO: Diff com `\n` final | **Corrigido** | `a\nb\nc` contra `a\nB\nc\nd` dá "+2 −1 · 2 iguais", com a nota "\ O texto antigo não tem quebra de linha no fim". |
| BAIXO: chaves duplicadas | **Parcial** | Há aviso no JSON (todas as operações) e no YAML em bloco ("⚠ … chave repetida (a)"). No YAML em fluxo (`{"a":1,"a":2}` em YAML → JSON), a chave duplicada não gera aviso e o resultado fica `{"a":2}` com "✔ YAML válido". |
| BAIXO: média do ping 0,0 ms | **Corrigido** | Mostra "Média: 0,032 ms". |
| BAIXO: estado vazio com o erro anterior | **Corrigido** | `estVazio` acompanha o erro atual no Ingest e no Diagram. |
| BAIXO: Rede, host vazio e IPv6 | **Corrigido** | Mostra "Informe o host (nome, IP ou URL)" e usa `[::1]:7360`. |
| BAIXO: Códigos, prévia de linha inválida | **Corrigido** | A prévia é ocultada e o estado vazio mostra "Linha 2: o EAN-13 só tem dígitos". |
| BAIXO: Códigos, linha de 5000 dígitos | **Corrigido** | A linha é truncada com "… (5000…". |
| BAIXO: CPF/CNPJ, linha de 3000 caracteres | **Corrigido** | A linha é truncada com "… (3000 caracteres)". |
| BAIXO: UUID, Maiúsculas não reformata | **Corrigido** | Reformata a lista atual. |
| BAIXO: Diagram, `#include` de C | **Corrigido** | `/usr/include/sys` dá "87 arquivos, 6 dependências". |
| BAIXO: Cron, frase OU e expressão vazia | **Corrigido** | Aparece "(basta um dos dois)", e a expressão vazia mostra uma dica com exemplo. |
| BAIXO: Senha, Copiar com a lista vazia | **Corrigido** | Copiar e Gerar ficam desabilitados. |

## Robustez da navegação

Testei Ctrl+1…8, a sequência 3, 1, 8, Ctrl+K com Esc e os 8 itens do menu lateral em três momentos: no início, no meio (depois dos erros no Ingest e no Diagram) e no fim. Os três passaram sem falhas.

## Memória (VmRSS)

| Momento | RSS |
|---|---|
| Início | 77,5 MB |
| Depois do Ingest e do Diagram (`/usr/include/sys`, `~`) | 165,8 MB |
| JSON com 2 MB em uma linha (Formatar, JSON → YAML, Minificar, YAML → JSON) | 183 a 203 MB, cada operação em 0,02 a 0,04 s |
| Depois de limpar | 168,2 MB |
| Fim | 173,3 MB |

Não encontrei sinal de vazamento.

## Bugs novos

### [ALTO] Etiquetas: só o primeiro caractere digitado é aplicado; o restante se perde
- **Onde:** Etiquetas, ZPL, edição do dado de um elemento.
- **Passos:**
  1. Ctrl+8, linguagem ZPL, clique em Modelo.
  2. Selecione "Texto: NOME DO PRODUTO".
  3. Digite `A`, `B` e `C` com `ui_type`, um caractere de cada vez.
- **Esperado:** o código fica com `^FDNOME DO PRODUTOABC^FS`.
- **Obtido:** o `edtDado` mostra `NOME DO PRODUTOABC`, mas o código e a lista ficam com `NOME DO PRODUTOA`.
  - Na primeira edição, a lista ganha o item "Config CI" no índice 0 (passa de 11 para 12 itens). Com isso, o índice selecionado passa a apontar para o elemento anterior (ex.: "Altura"), e as teclas seguintes são descartadas.
  - Num teste com `XY` seguido de `Z^XZ`, ficou `^FDXY^FS`.
- **Evidência:** `r6-steps.log`, busque `NOME DO PRODUTOA`.
- **Provável causa:** `desktop/rust/src/forms/etiquetas/zpldpl.rs:92-100`. O `edtDado_change` usa `data.escolhido`, um índice que não é ajustado quando `reescrever` insere o `^CI28` na lista. Como o novo elemento é de outro tipo, o `matches!(e.tipo, Texto|Barras|Qr)` ignora a edição.

### [MÉDIO] Etiquetas: o campo do dado fica com o texto antigo ao clicar no mesmo índice depois de Modelo ou de trocar a linguagem
- **Passos:**
  1. Em ZPL, selecione o índice 4 e edite o texto.
  2. Troque para DPL e clique em Modelo.
  3. Clique no índice 4 ("Texto: MINHA EMPRESA LTDA").
- **Obtido:** o `edtDado` continua com `NOME DO PRODUTOABC`, que veio da etiqueta anterior. Ao editar, esse texto antigo sobrescreve o elemento.
- **Provável causa:** `lstElementos_change` (zpldpl.rs:74) não dispara quando o índice não muda, e Modelo não recarrega o `edtDado`.

### [MÉDIO] Enter não aciona a ação nos campos de caminho e de host
- **Onde:**
  - Ingest e Diagram (`edtCaminho`): Enter não analisa a pasta. O resultado anterior continua na tela.
  - Rede (`edtPorta`): Enter não testa.
- **Esperado:** Enter equivale a Analisar ou Testar.

### [MÉDIO] JSON → YAML perde precisão e YAML → JSON recusa inteiros grandes
- Este item é o parcial do r5, detalhado na tabela de regressão acima.
- Além disso, a mensagem de YAML inválido cita "JSON number out of range", em inglês, num modo que é de YAML.

### [BAIXO] Mensagens em inglês
- JSON: "number out of range" e "expected ident" (no YAML colado em Formatar).
- RTSP: "Connection refused (os error 111)".

### [BAIXO] Ingest e Diagram: a situação fica genérica para `~` e `/root`
- O `lblSituacao` mostra "Não foi possível ler/analisar a pasta.", sem o ✖ e sem o motivo. O motivo só aparece no `estVazio`.

### [BAIXO] Outros
- **Cron:** `*/15 9-17 * * 1-5` é descrito como "das 9h às 17h", mas a última execução é às 17:45.
- **Diff:** `a` contra `a\n` mostra "Textos iguais (1 linha)" e, ao mesmo tempo, a nota de quebra de linha. O resumo deveria indicar que os textos diferem.
- **Senha:** depois de desmarcar e remarcar os grupos, a lista fica vazia até clicar em Gerar. Mudar o tamanho também não gera novas senhas.

## Verificado sem problemas (exploração com digitação real via `ui_type`)
- **JSON:** acentos em Formatar.
- **Regex:** `\d+`, substituição com `<$0>` e erro em português com o cursor na posição.
- **Hash:** confere com `sha256sum` para `ação🙂`.
- **Codificar:** Base64.
- **Diff:** comparação de textos digitados.
- **Cron:** o valor 61 gera um erro de faixa claro.
- **JWT:** UTF-8 no payload.
- **Senha:** o tamanho fica limitado a 4–256 e entradas como `abc` ou vazio voltam para 4.
- **Paleta:** a busca "json" com Enter abre a aba JSON ↔ YAML.
- **Rede:** um host inválido gera uma mensagem clara.

## Não testado
- A aparência visual, porque não havia captura de tela.
- Impressão real numa impressora ZPL/DPL.
- RTSP com uma câmera real.
- Diálogos nativos (Escolher pasta, Salvar).

## Sugestões de UX
- Definir um tamanho mínimo para a janela, ou permitir rolagem.
- Usar Enter como ação padrão nos campos de entrada.
- Na edição de etiquetas, manter o mesmo elemento selecionado quando a lista for reconstruída.
