# QA desktop AuraFetch, rodada 3 (2026-12-17)

App já em execução (pid 301698, `~/.cache/aylis/target/debug/aura_fetch`), dirigido pelo servidor MCP de QA em 127.0.0.1:7360. Esta rodada era para validar a correção do travamento das rodadas 1 e 2.

## Resultado: o app travou de novo, durante a navegação por teclado (passo 1). O teste foi interrompido, conforme a regra.

### [CRÍTICO] O app para de responder durante a sequência Ctrl+1..8 (o travamento não foi corrigido)
- Onde: janela principal, troca de ferramentas por atalho (navFerramentas / pilhaFerramentas)
- Estado inicial: Diagram selecionado; ui_tree e ui_items(navFerramentas) responderam normalmente (8 abas: Diagram, Ingest, RTSP, Rede, Texto e dados, Geradores, Validação, Etiquetas).
- Passos: 1. `ui_key {"target":"frmPrincipal","key":"1","modifiers":"Ctrl"}` e depois `ui_get lblTituloFerramenta.Caption`. 2. Repetir com Ctrl+2, Ctrl+3… (um ui_get depois de cada tecla).
- Esperado: cada atalho troca de ferramenta, e o ui_get devolve o título novo.
- Obtido: logo no começo do laço, as chamadas MCP passam a estourar o tempo limite (`curl` rc=28). Depois disso, nenhuma requisição é respondida: `ui_forms` com 30 s de limite e até `tools/list` (10 s) ficam sem resposta. O processo continua vivo, com a porta 7360 ainda em LISTEN. A thread principal fica parada em `poll_schedule_timeout`, sem nenhuma troca de contexto em 3 s (voluntary_ctxt_switches fixo em 28422): o laço de eventos não acorda mais. As threads `aylis-mcp-conex` ficam em `futex_do_wait`, aguardando a thread de UI. Também não houve redesenho nem tick de timer (tmrFilaPosts).
- Não consegui identificar a tecla exata que causou o travamento: a saída do laço ficou presa num buffer (pipe para `head`) e se perdeu quando encerrei o laço. O que se sabe é que aconteceu na primeira passada de Ctrl+1..8 (o teste rodou cerca de 2 min, e cada chamada travada consome 10 s). Como na rodada 2 (travou após Ctrl+7), o problema é na troca de ferramenta por atalho.
- Log: `/tmp/claude-1000/s/589858393844/scratchpad/aurafetch-qa3.log` está vazio (0 bytes). Não houve panic nem mensagem.
- Provável causa (sem ler o código): a thread de UI dorme em poll sem que nada a acorde. Ou um evento/wakeup é perdido na troca de form da FormStack, ou o despacho do MCP para a UI (fila de posts) não sinaliza o laço de eventos. Vale conferir se o post da requisição MCP acorda o event loop (waker/eventfd) e se a troca de ferramenta não deixa o laço em `ControlFlow::Wait` sem redesenho pendente.

## Não testado (bloqueado pelo travamento)
- Paleta Ctrl+K, cliques no menu lateral, as repetições 2 e 3 da navegação.
- Regressões: Cron, JWT, CPF/CNPJ com dígitos iguais.
- Todas as ferramentas (Diagram/Ingest com qa-dados, Regex, Diff, Codificar, Hash, JSON/YAML, UUID, Senha, Códigos, Rede, RTSP, Etiquetas).
- Parte visual (tema, avisos, estados vazio e de erro, editor), entradas enormes e Unicode.

## Sugestões
- Antes da rodada 4, reproduzir localmente com um laço automatizado de Ctrl+N alternado com ui_get (por exemplo 3 × 16 teclas) e só considerar o bug corrigido quando o laço passar inteiro.
- Logar (em debug) cada troca de ferramenta e cada requisição MCP recebida e respondida, para localizar o ponto exato do travamento.
- Fazer o servidor MCP devolver erro com tempo limite (por exemplo "UI não respondeu") em vez de deixar a conexão pendurada; `tools/list` não deveria depender da thread de UI.
