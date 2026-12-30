# QA desktop AuraFetch, rodada 4 (2026-12-17)

O teste foi feito às cegas, via servidor MCP de QA (`ui_*`), com o app já rodando (PID 312901, binário debug) e o renderizador por CPU no Linux.
Todos os passos ficaram registrados em `/tmp/claude-1000/s/589858393844/scratchpad/r4-steps.log`. As saídas da navegação estão em `nav.txt`, `nav-click.txt` e `pal.txt`, na mesma pasta. O log do app é `aurafetch-qa4.log`.
Não houve screenshots: esta sessão não tinha ferramenta de captura de tela. Toda a evidência vem de `ui_get`, `ui_tree` e `ui_items` e do log do app.

## Resultado da correção principal (o travamento na navegação)
- **Funcionou no começo da sessão.** Rodei Ctrl+1…8, ida e volta, 3 vezes (45 teclas), com `ui_tree` depois de cada uma. O título e o form visível bateram em 100% dos casos. Os cliques no NavigationRail (3×9) e a paleta Ctrl+K com busca e Enter (3×10, mais 14 buscas controladas) também foram corretos, sem travar e sem atraso.
- **Mais tarde, os atalhos de teclado do frmPrincipal pararam de funcionar** (ver o bug CRÍTICO abaixo). Por isso o teste parou, como pedem as regras.

## Bugs

### [CRÍTICO] Os atalhos de teclado do frmPrincipal (Ctrl+1…8, Ctrl+K, Ctrl+Shift+L) deixam de responder durante a sessão
- Onde: navegação global.
- Passos: a sequência exata está em `r4-steps.log`. No começo, Ctrl+1…8 e Ctrl+K funcionavam. Depois fiz o teste de Códigos, que disparou 12 panics em `codigos.rs:143`, e testei Rede, RTSP e Etiquetas. A partir daí, nenhuma tecla teve efeito. A primeira tecla que comprovadamente não fez nada foi `ui_key {"target":"frmPrincipal","key":"L","modifiers":"Ctrl+Shift"}` (linha ~127095 do log de passos). Depois dela, `{"key":"5","modifiers":"Ctrl"}`, `{"key":"1","modifiers":"Ctrl"}` e `{"key":"K","modifiers":"Ctrl"}` também foram ignoradas. Testei ainda com o alvo em frmRede.edtHost, btnTema, navFerramentas e frmRede.
- Esperado: as teclas trocam de ferramenta e abrem a paleta.
- Obtido: `ui_key` responde "ok", mas o título e o form visível não mudam (fica em "Geradores"/"Rede") e `pnlPaleta.visible` continua false. O resto do app continua respondendo: os cliques no menu, os handlers de Hash, Cron e UUID e o botão de tema funcionam. É, portanto, um travamento parcial, só do teclado global.
- Evidência: `r4-steps.log` (o final), `aurafetch-qa4.log` (os 12 panics e depois as mensagens "evento … adiado: um handler do mesmo form está rodando").
- Provável causa: suspeito que o panic em `desktop/rust/src/forms/geradores/codigos.rs:143` (subtract with overflow, dentro do handler de um form aninhado no frmPrincipal) deixe o form raiz marcado como "handler rodando". Com isso, o `frmPrincipal_keyDown` (`principal.rs:90`) passaria a ser adiado ou descartado. Não reiniciei o app (as regras proíbem), então não confirmei o gatilho exato isoladamente.

### [ALTO] Códigos: o handler entra em panic e a prévia nunca aparece
- Onde: Geradores > QR Code e códigos.
- Passos: 1. Digite em memLote qualquer código válido (ex.: EAN-13 `7891234567895`, ou `Olá 🙂` em QR Code). 2. Selecione a linha.
- Esperado: a prévia do código e o contador "1 válidos, 0 com erro".
- Obtido: `estVazio` continua visível, `bcdCodigo` fica oculto e o texto continua vazio. A dica mostra sempre "0 válidos, 0 com erro", inclusive quando só há linhas inválidas. O log registra `panicked at …/codigos.rs:143:25: attempt to subtract with overflow` (12 vezes).
- Provável causa: `codigos.rs:143` usa `self.data.linhas.len() - self.data.validas.len()`, mas `self.data.linhas` nunca é preenchido (a variável local `linhas` não é guardada). A conta dá 0 − n e estoura. O resto da função (a prévia) nunca roda.

### [ALTO] Diff não recalcula quando o usuário digita
- Onde: Texto e dados > Diff.
- Passos: 1. Digite em "antigo" `a/b/c` e em "novo" `a/B/c/d`.
- Esperado: o diff e o resumo atualizam.
- Obtido: nada muda. Só alternar "ignorar espaços" recalcula. O log mostra `frmDiff.memNovo disparou um handler que espera …components::Memo` a cada edição.
- Provável causa: `desktop/rust/src/forms/texto/diff.rs:23`. O `memTexto_change` declara `_sender: crate::generated::Memo`, mas `memAntigo` e `memNovo` são `CodeEditor`.

### [MÉDIO] Diagram: uma análise antiga sobrescreve a mais nova (condição de corrida)
- Passos: 1. Abra `~` (a análise leva mais de 2 minutos, sem progresso e sem botão de cancelar). 2. Enquanto isso, abra `qa-dados/src`, que aparece na hora. 3. Espere.
- Obtido: cerca de 30 segundos depois, o rótulo e o grafo voltam para `/home/… — 137795 arquivos` e a pasta escolhida por último se perde.
- Esperado: descartar o resultado de uma análise antiga, ou cancelá-la.

### [MÉDIO] Ingest e Diagram: depois de um erro, o conteúdo anterior continua na tela e Copiar copia o projeto errado
- Passos: 1. Faça o Ingest de qa-grande. 2. Informe `/nao/existe` e clique em Abrir. 3. Clique em Copiar.
- Obtido: a situação mostra "✖ Não abri…", mas memTexto e memResumo continuam com qa-grande. A área de transferência recebeu "Projeto: qa-grande…". O mesmo acontece no Diagram, onde o grafo anterior continua visível.

### [MÉDIO] Rede: `localhost` dá porta fechada quando o serviço escuta só em 127.0.0.1
- Passos: host `localhost`, porta 7360 (o MCP escuta em 127.0.0.1:7360).
- Obtido: "✖ localhost:7360 fechada ou filtrada (Connection refused)". Com `127.0.0.1`, o resultado é "✔ aberta". Parece que só o primeiro endereço resolvido (::1) é testado, sem tentar o IPv4.

### [MÉDIO] Rede: uma porta inválida não mostra erro e o resultado anterior fica na tela
- Passos: em Porta, use `''`, `abc`, `99999`, `-1`, `7360,7361` ou `7360-7362` e clique em Testar.
- Obtido: nada muda (continua "✔ 127.0.0.1:7360 aberta"). A porta `0` é aceita e testada.

### [MÉDIO] Codificar: Inverter depois de um erro apaga a entrada do usuário
- Passos: Base64 > Decodificar, entrada `!!!` (dá erro) e depois Inverter.
- Obtido: a entrada e a saída ficam vazias ("0 → 0 caracteres"). O `!!!` digitado se perde.

### [MÉDIO] Senha: com todos os grupos desmarcados, Gerar não avisa e mantém as senhas antigas
- Obtido: as senhas antigas (256 caracteres) continuam com tamanho=12, e a força mostra "0 bits — —". Não aparece mensagem e o botão continua habilitado.

### [MÉDIO] Etiquetas: o texto do usuário entra cru no ZPL e o UTF-8 não é declarado
- Passos: selecione o elemento "MINHA EMPRESA LTDA" e mude o dado para `Ação 🙂 ^FS^XZ`.
- Obtido: `^FDAção 🙂 ^FS^XZ^FS`. O `^XZ` encerra a etiqueta no meio. O modelo também não tem `^CI28`, então os acentos tendem a sair errados na impressora.

### [MÉDIO] Cron: `@daily`, `@weekly` e `@reboot` não são aceitos e a mensagem é enganosa
- Obtido: "✖ A expressão precisa de 5 campos (tem 1)". As expressões que testei de 5 campos estão corretas: `*/15 9-17 * * 1-5` mostra 18/12 09:00, 09:15… e as inválidas (60, */0, 5-1, 7 campos, emoji) são recusadas.

### [MÉDIO] Rede: a média do ping mostra sempre "0.0 ms" com o sistema em pt_BR
- Obtido: "Média: 0.0 ms", embora o próprio ping mostre `tempo=0.023 ms`. O parser provavelmente procura `time=`/`rtt`.

### [BAIXO] Paleta: a busca "rede" abre RTSP
- O primeiro item é RTSP, depois Rede, e o Enter abre RTSP. O item com nome exato deveria vir primeiro.

### [BAIXO] Diagram e Ingest: `/root` sem permissão mostra "0 arquivos" em vez de um erro de permissão

### [BAIXO] RTSP: "Ao vivo" com conexão recusada mostra o player vazio
- `pnlVideo` fica visível e `estVazio` some, embora o diagnóstico mostre o erro. Com a URL vazia, Testar e Foto não mostram nenhuma mensagem.

### [BAIXO] JSON/YAML: depois de um erro, a saída anterior continua na tela; com a entrada vazia aparece "✔ válido"; chaves duplicadas são aceitas sem aviso; o editor continua com `syntax=json` mesmo em "YAML → JSON"

### [BAIXO] CPF/CNPJ: as linhas com emoji ou dígitos de largura total (`１２３`) aparecem em branco no resultado ("✖   — Não tem 11…"). O usuário não sabe a que linha cada erro se refere

### [BAIXO] Textos
- "1 linhas" e "1 arquivos" (Ingest).
- Cron: "Nos minutos */15 das horas 9-17" e "no mês JAN" sem tradução.
- Regex: o erro aparece em inglês cru ("regex parse error … unclosed group").
- Codificar e Base64: "Invalid symbol 33, offset 0".

## Regressões verificadas (as correções funcionaram)
- JWT (rodada 1), todos corrigidos:
  - O token vazio ou inválido limpa o cabeçalho, o payload e as datas.
  - Trocar o segredo mantém o payload editado.
  - O payload inválido em Assinar mostra "✖ Não assinou: Payload não é JSON válido…".
  - `exp` 1e300 aparece como "exp inválido".
  - `nbf` no futuro é sinalizado.
  - O prefixo "Bearer " é removido.
- CPF e CNPJ com todos os dígitos iguais mostram "inválido: todos os dígitos são iguais". O CNPJ alfanumérico `12.ABC.345/01DE-35` é aceito.
- Hash: MD5, SHA-1, SHA-256 e SHA-512 batem com `*sum` (texto com acento e emoji, texto vazio e 1,6 MB). O salt é aplicado como sufixo (texto+salt).
- Ingest e Diagram com qa-dados:
  - 6 arquivos. `.gitignore` respeitado (`segredo.txt` e `a.log` ficam de fora), `bin.dat` excluído e `ação_é.txt` incluído.
  - A árvore está correta e mostra 224 tokens (pela regra chars/4 seriam ~300; não verifiquei com tokenizer).
  - Os caminhos entre aspas são aceitos.
  - Um arquivo no lugar de pasta, um caminho inexistente e um caminho vazio mostram mensagens claras.
  - Um arquivo de 2,7 MB vai para "Só na árvore".
- Entradas de mais de 1 MB (Regex 1,6 MB, Codificar e Hash 1,6 MB, JSON 2,6 MB) foram processadas em cerca de 1 s, sem travar. O Regex para em 1000 ocorrências e avisa.
- RTSP: a validação do esquema, do host vazio ou unicode e da porta 99999 funciona. `rtsp://127.0.0.1:8554/x` dá "Sem conexão… Connection refused". Salvar a câmera esconde a senha na lista e não duplica.
- Etiquetas: os modelos ZPL e DPL, a lista de elementos, mover e editar o dado e Imprimir em 127.0.0.1:1 dão erro claro.

## Não testado / inconclusivo
- **Ctrl+Shift+L:** não alternou o tema em nenhuma variação de `modifiers`, mas isso já aconteceu depois que o teclado global parou (ver o CRÍTICO). Não deu para separar a falha do atalho de uma limitação do `ui_key`. O botão de tema funciona.
- **Avisos ("copiado"):** o `ToastStack` não expõe itens pelo MCP, então não deu para verificar os avisos. A cópia em si funciona (conferi com `wl-paste`).
- **Conteúdo visual:** a aparência do grafo do Diagram, o contraste, o tema claro e o escuro, o redimensionamento e o foco por Tab não foram verificados, porque não havia captura de tela.
- **Funções ainda não exercitadas:** o DNS só foi testado com `localhost` (dá NXDOMAIN, o que indica consulta ao resolvedor sem usar /etc/hosts). PTZ/ONVIF, MJPEG, Labelary (serviço externo), Salvar e Escolher (diálogos nativos) e Meu IP (externo) também não foram testados.
- **Testes interrompidos:** os testes de layout e o restante da parte visual pararam no bug CRÍTICO.

## Sugestões de UX
- Mostrar progresso e um botão Cancelar na análise de pastas grandes, e avisar antes de analisar `~`.
- Limpar a saída ou desabilitar Copiar/Salvar quando a entrada fica com erro, de forma padronizada em todas as ferramentas.
- Na paleta, dar prioridade ao item cujo nome bate exatamente com a busca.
- Deixar claro se o rótulo do botão de tema mostra o estado atual ou a ação.
- Na dica do salt do Hash, dizer que ele é concatenado ao final do texto.
