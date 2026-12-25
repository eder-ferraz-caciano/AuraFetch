# QA desktop AuraFetch, rodada 5 (2026-12-17)

Teste às cegas via servidor MCP de QA (`ui_*`), com o app já rodando (PID 394007, build release). Não reiniciei nem recompilei o app.
- Passos e saídas: `/tmp/claude-1000/s/589858393844/scratchpad/r5-steps.log` (13,6 mil linhas). Helper: `q.py`, na mesma pasta.
- Log do app: `aurafetch-qa5.log`. Tem só 3 linhas informativas, sem nenhum panic.
- Não houve screenshots: esta sessão não tinha ferramenta de captura. A evidência vem de `ui_get`, `ui_tree` e `ui_items`.

## Resumo
- **O app não travou nem caiu.**
- **Navegação global, sempre 100% OK.** Testei atalhos Ctrl+1…8 (11 teclas), Ctrl+K com Esc e cliques no menu lateral (8 itens). Repeti o teste no início, depois de cada ferramenta testada com erro provocado (14 vezes), depois de uma rajada de 120 Ctrl+N concorrentes e no fim. No fim, testei também com o foco em `frmZplDpl.edtDado`.
- **Paleta:** a busca e o Enter abrem a ferramenta e a aba interna certas (Senha, Códigos, Diff, JWT, Cron).
- **Tema:** Ctrl+Shift+L alterna o tema.
- **Memória (RSS):**
  - 78 860 KB no início.
  - 221 828 KB no fim, depois de entradas de 2 MB, de um diff de 20 mil linhas e de análises de 4 mil arquivos.
  - Repeti 5 vezes a análise de `/usr/include` e o RSS foi a 227 660 KB (+6 MB). Não há indício claro de vazamento, mas a memória não volta depois de limpar as entradas.

## Tabela de regressão (itens do r4)
| Item r4 | Status | Observação |
|---|---|---|
| CRÍTICO atalhos globais param | **Corrigido** | Funcionaram a sessão inteira, inclusive depois dos erros. |
| ALTO Códigos panic/sem prévia | **Corrigido** | A prévia aparece e o contador está certo ("1 válidos, 3 com erro"). Sem panic. |
| ALTO Diff não recalcula | **Corrigido** | Recalcula ao digitar. Bug novo: o `\n` final (ver abaixo). |
| MÉDIO Diagram corrida com `~` | **Corrigido** | `~` é recusado na hora (">20 mil arquivos"). Há progresso ("Analisando 73 arquivos…") e o botão Cancelar funciona. A pasta nova não é sobrescrita pela análise antiga (acompanhei por 30 s). |
| MÉDIO limpeza após erro (Ingest/Diagram) | **Não corrigido** | Ver bug abaixo. |
| MÉDIO Rede localhost/IPv6 | **Corrigido** | `localhost:7360` dá "aberta". |
| MÉDIO Rede porta inválida | **Corrigido** | Mensagens claras para vazio, abc, 99999, -1, 0, lista e faixa. |
| MÉDIO Codificar Inverter após erro | **Corrigido** | A entrada é mantida e aparece "Não há resultado para inverter". |
| MÉDIO Senha sem grupos | **Corrigido** | Limpa a saída, mostra a mensagem e desabilita Gerar. |
| MÉDIO ZPL texto cru / sem ^CI28 | **Parcial** | Texto vai com `^FH` e escape `_5E`, e `^CI28` é inserido. O dado do QR Code continua cru, e o DPL aceita quebra de linha. |
| MÉDIO Cron @daily etc. | **Corrigido** | Aceita @daily, @weekly, @monthly, @yearly, @annually, @hourly e @midnight (sem diferenciar maiúsculas). @reboot mostra uma explicação e @foo dá erro claro. |
| MÉDIO Rede média ping 0.0 | **Parcial** | Agora "Média: 0,0 ms" com `avg 0.030`: a casa decimal arredonda para zero. |
| BAIXO Paleta "rede" abre RTSP | **Corrigido** | |
| BAIXO /root mostra 0 arquivos | **Corrigido** | "Sem permissão para ler /root". |
| BAIXO RTSP player vazio / URL vazia | **Corrigido** | |
| BAIXO JSON/YAML | **Parcial** | Corrigidos: a saída é limpa no erro, a entrada vazia não diz "válido" e o `syntax` do editor segue a operação. Chaves duplicadas continuam aceitas sem aviso. |
| BAIXO CPF/CNPJ emoji/largura total | **Corrigido** | `🙂` gera "Não tem dígitos…" e `１２３` aparece como `123`. |
| BAIXO textos (plural, Cron, Regex, Base64) | **Corrigido** | "1 arquivo", "em janeiro", erros de Regex e Base64 em português e com posição. |

## Bugs

### [MÉDIO] Ingest e Diagram: depois de um erro, o resultado anterior continua na tela e Copiar copia o projeto anterior
- Onde: Ingest e Diagram.
- Passos: 1. No Ingest, analise `qa-dados`. 2. Informe `/nao/existe` e clique em Analisar. 3. Clique em Copiar.
- Esperado: limpar a saída ou desabilitar Copiar.
- Obtido: a situação mostra "✖ Não abri /nao/existe…", mas `memTexto` e `memResumo` continuam com qa-dados, `btnCopiar` fica habilitado e a área de transferência recebe "Projeto: qa-dados…".
  - O mesmo acontece no Diagram com `/nao/existe` e com o caminho vazio: `grfDiagrama` continua visível com a análise anterior.
  - Com `/root`, `~` ou um arquivo, a tela é limpa.
- Evidência: `r5-steps.log`. Procure `/nao/existe`.

### [MÉDIO] Etiquetas: o dado do QR Code entra cru no ZPL
- Passos: 1. ZPL > Modelo. 2. Selecione "QR Code: https://exemplo.com.br". 3. Mude o dado para `AB^XZ~ç`.
- Obtido: `^FDQA,AB^XZ~ç^FS`. O `^XZ` encerra a etiqueta no meio.
  - O texto e o Code 128 já saem com `^FH` e `_5E`.
- Esperado: escapar o dado como nos outros elementos.

### [MÉDIO] Etiquetas DPL: uma quebra de linha no dado injeta comandos
- Passos: 1. DPL > Modelo. 2. No texto "MINHA EMPRESA", coloque `Ação\r\nE<STX>L`.
- Obtido: o código passa a ter `...028Ação\r\nE\x02L\n...`. O `E` encerra a etiqueta e o restante vira uma etiqueta nova.
- Esperado: remover ou recusar CR, LF e caracteres de controle no dado.

### [MÉDIO] Etiquetas: a mensagem de situação fica invisível com a janela de 1000 px ou menos
- Passos: redimensione a janela (`frmPrincipal.width`) para 1000×700 e abra Etiquetas.
- Obtido: `lblSituacao` tem rect `[991,134,0,44]` (largura 0) e `lblPrevia` tem largura 0, por isso os erros de Imprimir ficam invisíveis.
  - A 640×480 também ficam fora da janela:
    - Etiquetas: `edtImpressora`, `btnImprimir` e o painel de elementos.
    - Ingest: `btnSalvarResumo` e `lblSituacao`.
    - Códigos: `btnSalvarLote` e `lblDica`.
    - RTSP: `btnSalvarFoto`, `trkPanX` e `trkPanY`. O `memDiagnostico` fica com altura 0.
- Esperado: quebrar a linha ou rolar, ou definir um tamanho mínimo para a janela. A janela aceitou 640×480 sem restrição.

### [MÉDIO] JSON: Minificar e Formatar alteram números grandes sem avisar
- Passos: Minificar, entrada `{"n": 12345678901234567890123}`.
- Obtido: `{"n":1.2345678901234568e+22}` e a mensagem "✔ JSON válido". O número perde precisão.
  - Em Formatar, `1.0e2` vira `100.0`.
- Esperado: preservar o número literal ou avisar da perda de precisão.

### [BAIXO] Diff: uma diferença só no `\n` final marca a última linha como removida e adicionada
- Passos: antigo `a\nb\nc`, novo `a\nB\nc\nd`.
- Obtido: "+3 adicionadas · −2 removidas · 1 igual", com `- c` e `+ c`.
  - `a` contra `a\n` dá "+1 −1".
  - Com o `\n` final nos dois textos, o resultado fica certo: "+2 −1 · 2 iguais".
- Esperado: tratar a última linha sem `\n` como igual, ou indicar "sem quebra de linha no fim".

### [BAIXO] JSON/YAML: chaves duplicadas continuam aceitas sem aviso (vem do r4)
- `{"a":1,"a":2}` vira `a: 2` e `a: 1\na: 2` vira `{"a": 2}`, sempre com "✔ válido". Um dado é descartado em silêncio.

### [BAIXO] Rede: a média do ping arredonda para 0,0 ms
- Com `rtt avg 0.030`, aparece "Média: 0,0 ms". Use mais casas decimais quando o valor for menor que 1 ms.

### [BAIXO] Ingest e Diagram: o estado vazio mostra a mensagem do erro anterior
- Passos: 1. Ingest `~`. 2. Ingest `/etc/hostname`.
- Obtido: a situação mostra "é um arquivo, não uma pasta", mas o `estVazio` continua com "A pasta tem mais de 20 mil arquivos…".
- No Diagram, de `/root` para `/etc/hostname`, o `estVazio` continua com "Sem permissão para ler /root".

### [BAIXO] Rede: mensagens
- Com o host vazio, aparece "✖ Host inválido: " (sem o nome). O esperado seria "Informe o host".
- IPv6 aparece como `::1:7360`, que é ambíguo. O esperado seria `[::1]:7360`.

### [BAIXO] Outros
- **Códigos:**
  - Selecionar uma linha inválida na lista mantém a prévia da linha válida anterior, sem indicar que a prévia não é a da linha selecionada.
  - Uma linha de 5000 dígitos aparece inteira na lista.
- **CPF/CNPJ:** uma linha de 3000 caracteres é repetida inteira no resultado, sem truncar.
- **UUID:** marcar "Maiúsculas" ou "Sem hífens" não reformata a lista atual, só a próxima geração.
- **Diagram:** `/usr/include` resulta em "5256 arquivos, 0 dependências", porque os `#include` de C não são reconhecidos. Não sei se C deveria ser suportado.
- **Cron:**
  - `0 0 1 jan-mar mon` é descrito como "…em janeiro, fevereiro, março ou segunda". A frase é ambígua, embora as datas estejam certas (semântica OU).
  - Com a expressão vazia, nenhuma dica aparece.
- **Senha:** `btnCopiar` fica habilitado quando a lista está vazia (sem grupos marcados).

## Verificado sem problemas (exploração)
- Hash: os resultados batem com `sha256sum` e `md5sum`, inclusive com acento, emoji e salt.
- JWT:
  - Decodifica UTF-8 e `exp` vencido.
  - Remove o prefixo `Bearer`.
  - Com `alg: none`, mostra "Só sei conferir HS256…".
  - Detecta uma assinatura adulterada.
  - Assinar exige o segredo e um payload que seja objeto.
- Codificar: Base64, Base64 URL, URL e Hex funcionam nos dois sentidos. Erros:
  - `%ZZ` mostra "não é hexadecimal".
  - Hex com número ímpar de dígitos mostra um erro claro.
  - Conteúdo binário mostra "O conteúdo não é texto UTF-8 (é binário)".
  - Uma entrada de 2 MB foi processada sem atraso.
- Regex:
  - As posições contam caracteres, não bytes.
  - Grupos nomeados e substituição com `$0` e `${n}` funcionam.
  - `(a*)*b` em 5000 caracteres não trava.
- UUID:
  - v4, v7 e v1 têm o formato correto e o timestamp da v7 confere.
  - A quantidade fica limitada a 1–1000.
  - 20 cliques rápidos não geraram duplicatas.
- Senha: o tamanho fica limitado a 4–256 e a quantidade a 1–100. A entropia está coerente.
- Paleta:
  - Busca sem acento ("codigos") e em maiúsculas ("CRON") funciona.
  - Sem resultado (`zzz`, emoji, 500 caracteres), o Enter não faz nada e a paleta continua aberta.
- Concorrência: 12 cliques simultâneos em Analisar e 120 Ctrl+N concorrentes não causaram travamento nem estado inconsistente.

## Não testado
- Aparência visual (contraste, temas, grafo do Diagram, foco por Tab): não havia captura de tela.
- A digitação real por teclado: o `ui_type` em Memo e CodeEditor não alterou o texto, então usei `ui_set text`. Não sei se a limitação é do MCP ou do app.
- Diálogos nativos (Escolher, Salvar, Arquivo), Labelary, Meu IP e DNS externo (só testei NXDOMAIN e localhost), PTZ/ONVIF e MJPEG com câmera real.
- Avisos do `ToastStack`: o MCP não expõe os itens.
- Os itens do grafo do Diagram (`ui_items` vazio).

## Sugestões de UX
- Padronizar, em todas as ferramentas, o tratamento de erro: limpar a saída e desabilitar Copiar/Salvar.
- Definir um tamanho mínimo de janela ou fazer as barras de ferramentas quebrarem linha.
- No Diff, mostrar "sem quebra de linha no fim do arquivo" em vez de marcar a linha como alterada.
- No Minificar e no Formatar do JSON, preservar os números literais.
- Truncar as linhas muito longas nas listas de resultado (Códigos, CPF/CNPJ).
