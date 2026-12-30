# QA desktop AuraFetch, rodada 7 (2026-12-17)

- **Build:** release, PID 465891 (`aura_fetch`). Acesso pelo servidor MCP de QA (127.0.0.1:7360). O app não foi reiniciado.
- **Log de passos:** `/tmp/claude-1000/s/589858393844/scratchpad/r7-steps.log` (~27 mil linhas). Scripts: `e8.py`, `e9.py`, `r1.py`–`r6.py`, `lay.py`, `ov.py`, `nar.py`, `jwt.py`, `ex.py`, `ex2.py`, `fin.py` na mesma pasta.
- **Log do app:** `aurafetch-qa7.log` vazio, sem panic nem erro.
- **Estabilidade:** nenhum travamento ou queda.
- **Limitação:** sem captura de tela. O layout foi avaliado pelos retângulos do `ui_tree`. Atenção: abas ocultas mantêm retângulos antigos até serem exibidas, então só os valores medidos com a aba visível foram usados.
- **Observação de ferramenta:** o `ui_type` num campo que recebe o foco vindo de outro controle seleciona todo o texto, e o primeiro caractere substitui o conteúdo. Isso também acontece na Rede (`edtHost`), então é comportamento geral do framework (como focar com Tab) e não foi contado como bug.

## Regressão do r6

| Item do r6 | Situação | Observação |
|---|---|---|
| ALTO: Etiquetas, só o 1º caractere digitado era aplicado | **Corrigido** | Em ZPL e em DPL, digitando caractere a caractere `XY` e depois `Z^~`, o código acompanha: ZPL `^FH^FDNOME DO PRODUTOXYZ_5E_7E^FS`, DPL `1A1000300067050NOME DO PRODUTOXYZ^~`. A seleção continua no mesmo elemento depois da inserção de "Config CI". Também conferido com `ABÇ~^ç🙂` (`^FH^FD…ABÇ_7E_5Eç🙂^FS`). |
| MÉDIO: `edtDado` com texto antigo depois de Modelo ou de trocar a linguagem | **Corrigido** | Trocar a linguagem limpa a seleção e o `edtDado`. Depois de Modelo, clicar no mesmo índice 4 carrega `NOME DO PRODUTO`, e a edição gera `^FDNOME DO PRODUTOW^FS`. |
| MÉDIO: Enter não acionava a ação (caminho, host, porta) | **Corrigido** | Enter no `edtCaminho` analisa (Ingest e Diagram). Enter no `edtPorta` testa a porta, Enter no `edtHost` faz o ping e Enter no RTSP testa. |
| MÉDIO: JSON → YAML perdia a precisão, YAML → JSON recusava inteiros grandes | **Corrigido** | `12345678901234567890123` é preservado nos dois sentidos. `1.0e+2` foi ignorado, conforme a nota da equipe. |
| BAIXO: mensagens em inglês | **Parcial** | RTSP: "Sem conexão com 127.0.0.1:1: conexão recusada". JSON/YAML em português. **Etiquetas → Imprimir** ainda mostra "Connection refused (os error 111)". |
| BAIXO: situação genérica para `~` e `/root` | **Corrigido** | "✖ Sem permissão para ler /root…" e "✖ A pasta tem mais de 20 mil arquivos…", no Ingest e no Diagram. |
| BAIXO: Cron "das 9h às 17h" | **Corrigido** | Agora diz "das 9h às 17h45". |
| BAIXO: Diff `a` × `a\n` como "Textos iguais" | **Corrigido** | Mostra "Diferem só na quebra de linha do fim". |
| BAIXO: Senha, desmarcar e remarcar os grupos deixava a lista vazia | **Parcial** | Mudar o tamanho regenera (20 → 20 caracteres). Desmarcar os 4 grupos e remarcá-los ainda deixa a lista vazia até clicar em Gerar. A lista também começa vazia na primeira abertura da aba. |
| (r5) BAIXO: chave duplicada em YAML de fluxo | **Não corrigido** | `{"a":1,"a":2}` em YAML → JSON dá `{"a": 2}` com "✔ YAML válido". Em bloco (`a: 1\na: 2`) aparece o aviso. |
| (r5) MÉDIO: situação das Etiquetas invisível com ≤1000 px | **Corrigido** | Com 1000×700 e 760×640, o `lblSituacao` fica dentro da janela (largura 846 e 606), e as opções quebram linha. |

## Robustez

- **Navegação:** Ctrl+1…8, a sequência 3, 1, 8, Ctrl+K com Esc e os 8 itens do menu lateral passaram no **início**, no **meio** (depois dos erros no Ingest e no Diagram e dos testes de layout) e no **fim**.
- **RSS:** 80,2 MB no início e 182,9 MB no fim (depois do Ingest e do Diagram com `~`, que varre mais de 20 mil arquivos). A faixa é a mesma do r6 (77 → 173 MB).
- **Tamanhos de janela:** com `ui_set width/height` para 760×640 e 1000×700, nenhum controle visível passa da janela, e não há sobreposição entre irmãos. Pedir 500×400 é limitado a 760×640.

## Bugs novos

### [ALTO] JWT: o payload some com 760×640
- **Onde:** Validação → JWT, com a janela em 760×640, que é o mínimo suportado.
- **Passos:** 1. Redimensione para 760×640. 2. Ctrl+7, aba JWT. 3. Cole um token válido.
- **Esperado:** cabeçalho, payload e datas visíveis, empilhados se necessário.
- **Obtido:** `memPayload` fica com rect `[429, 350, 0, 257]`, ou seja, **largura 0**. `memCabecalho` (121, largura 300) e `memDatas` (427, largura 300) ocupam a linha. Com 1000×700, o payload tem 230 px; com 1200, 430 px. O payload, que é a parte principal da ferramenta, fica invisível.
- **Evidência:** `jwt.py` e `r7-steps.log`.

### [MÉDIO] Etiquetas: trocar a linguagem não converte a etiqueta e reinterpreta o código como "?"
- **Passos:** 1. ZPL, Modelo (11 elementos). 2. Troque para Datamax (DPL).
- **Obtido:** o código continua em ZPL (`^XA…`). A lista vira 18–19 itens `? ^XA`, `? ^PW800`… e a situação mostra "19 elementos", sem nenhum aviso de que o código não é DPL. Na volta para ZPL, os elementos reaparecem. Para obter DPL é preciso clicar em Modelo, o que descarta as edições.
- **Esperado:** converter a etiqueta, ou ao menos avisar que o código não é da linguagem escolhida ("19 elementos" sugere que deu certo).

### [MÉDIO] Etiquetas: Code 128 aceita caracteres que não codifica
- **Passos:** selecione "Barras: 7891234567890" e digite `é|` (ZPL) ou `ç` (DPL).
- **Obtido:** o código vira `^FDé|^FS` (ZPL) ou `1B102003001920802çX` (DPL), sem erro. A situação mostra só "12/13 elementos". O caractere TAB digitado é descartado em silêncio.
- **Esperado:** validar como a ferramenta Códigos faz, com o erro por linha.

### [MÉDIO] Rótulos de resultado com largura ~0 em 760×640
- **Regex:** `lblTotal` com largura 4 ("3 ocorrência(s)" e os erros de padrão não aparecem).
- **Codificar:** `lblInfo` em x=767, largura 0 ("4 → 8 caracteres").
- **Senha:** `lblForca` com largura 6 ("128 bits — muito forte").
- Os três ficam corretos com 1000×700. O mais grave é o do Regex, porque a mensagem de padrão inválido também vai nesse rótulo.

### [BAIXO] Etiquetas: `edtDado` editável sem elemento de dado
- Sem seleção (depois de trocar a linguagem), ou com "Linha"/"Largura" selecionados, o campo aceita texto (testei 2000 caracteres) e nada acontece. O campo deveria ficar desabilitado.

### [BAIXO] Etiquetas: Enter no campo da impressora não imprime
- Com `edtImpressora` preenchido, Enter não aciona Imprimir. É inconsistente com os outros campos, que agora aceitam Enter.

### [BAIXO] CPF/CNPJ: o eco da linha inválida não é o que foi digitado
- `ção` aparece como "✖ O — Não tem 11…", e `ab.c-1` aparece como "✖ ABC1". O usuário não reconhece a própria linha. Melhor ecoar o texto original.

### [BAIXO] Outros
- **Etiquetas → Imprimir:** "Connection refused (os error 111)" em inglês.
- **Regex:** `a{2,1}` mostra só "sintaxe inválida", sem dizer que o mínimo é maior que o máximo.
- **Cron:** `0 0 31 2 *` descreve normalmente e só abaixo aparece "Nenhuma execução nos próximos 5 anos". Poderia avisar na descrição.
- **Etiquetas em 760×640:** `nbxPasso` com 34 px e prévia com 136 px. Provavelmente fica apertado (não confirmado visualmente).

## Verificado sem problemas
- Ingest e Diagram com pasta de teste, caminhos inexistentes, `/root` e `~`.
- Rede: porta aberta, porta fechada e porta não numérica (mensagem clara).
- RTSP: conexão recusada, em português.
- JSON/YAML: vírgula sobrando, YAML incompleto e chave duplicada em bloco.
- Hash `abc` com os valores conhecidos.
- Codificar Base64 de `ação`.
- Regex com grupo nomeado e parêntese aberto.
- Cron: 4 campos, 61, @daily, 7 = domingo e dia OU semana.
- CPF/CNPJ, inclusive o CNPJ alfanumérico.
- Códigos: EAN-13 com 12 dígitos e com DV errado; QR com 3007 caracteres ("longo demais").
- JWT: exp vencido, UTF-8 e Assinar/verificar.
- DPL: o STX digitado é removido.

## Não testado
- Aparência visual real (sem captura de tela), impressão real, câmera RTSP real, diálogos nativos (Escolher pasta, Salvar) e o redimensionamento real pelo compositor Wayland (usei `ui_set`).

## Sugestões de UX
- Com a janela estreita, empilhar os painéis do JWT e colocar os rótulos de resultado numa linha própria.
- Avisar quando o código não corresponde à linguagem escolhida, ou converter a etiqueta.
- Desabilitar o `edtDado` para elementos sem dado.
- Gerar senhas automaticamente ao abrir a aba e ao reativar os grupos.
