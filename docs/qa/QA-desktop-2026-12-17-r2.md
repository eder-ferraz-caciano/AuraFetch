# QA às cegas: AuraFetch desktop (Aylis), rodada 2 (2026-12-17)

Ambiente: o app já estava em execução, dirigido pelo servidor MCP de QA em 127.0.0.1:7360. Log em /tmp/claude-1000/s/589858393844/scratchpad/aurafetch-qa2.log.
Resultado: **o teste foi interrompido de novo logo no início.** O app parou de responder na primeira troca de ferramenta por atalho (Ctrl+7). Seguindo as restrições, não reiniciei o app e parei o teste.

## O que deu para ver antes do travamento
- `ui_tree` e `ui_get` funcionaram. A tela inicial era o Diagram, com os novos `edtCaminho`, `btnAbrirCaminho` e `estVazio`, mais `btnTema`, `tstAvisos`, `pnlPaleta` e `cmdPaleta`.
- O FAB do NavigationRail foi resolvido: `fab_icon` agora está vazio, então o botão não aparece mais. O bug BAIXO da rodada 1 está corrigido.
- Os dados de teste foram criados em /tmp/claude-1000/s/589858393844/scratchpad/qa-dados, mas não chegaram a ser usados. O projeto tem TS e Rust com imports, `.gitignore` (ignorando `segredo.txt` e `*.log`), `bin.dat` binário, `ação_é.txt` e a subpasta `src/sub`.

## Bugs

### [CRÍTICO] O app congela (para o MCP) ao trocar de ferramenta com Ctrl+7; o travamento da rodada 1 continua
- Onde: atalho global Ctrl+1…8 (frmPrincipal_keyDown), indo para Validação
- Passos: 1. App aberto no Diagram (estado inicial). 2. `ui_key {"target":"frmPrincipal","key":"7","modifiers":"Ctrl"}`, que responde "ok". 3. Qualquer chamada seguinte (`ui_get lblTituloFerramenta`, `ui_tree`, `ui_forms`).
- Esperado: a tela troca para Validação e o app continua respondendo.
- Obtido: todas as chamadas seguintes devolvem "o app não respondeu a tempo". Esperei mais de 3 min, sem recuperação. O processo (pid 291025) continua vivo, com a thread principal parada em `poll_schedule_timeout`. O tempo de CPU ficou fixo (34 ticks), então não é um laço infinito. O timer de contorno `tmrFilaPosts` (que chama `process_posted`) não destravou o app.
- Log, a única linha: `aylis: evento de frmPrincipal.navFerramentas adiado: um handler do mesmo form está rodando`
- Evidência: o log acima; o estado das threads lido em /proc/291025/task/*/wchan.
- Provável causa: em desktop/rust/src/forms/principal.rs:172, `ir_para` chama `navFerramentas.set_item_index` dentro de `frmPrincipal_keyDown`. Isso dispara `navFerramentas_change` no mesmo form enquanto o handler da tecla ainda roda. O Aylis adia o evento, e esse evento adiado aparentemente nunca é reprocessado: o loop de eventos não acorda, provavelmente porque o `wake` se perde. É o mesmo padrão da rodada 1 (lá, o log também tinha "evento ... adiado"). A causa está no despacho de eventos adiados do Aylis 0.26, ou na reentrada provocada por set_item_index dentro de um handler. Sugestão: não alterar o `item_index` do rail de dentro de outro handler do mesmo form (ou suprimir o evento de change), e corrigir no Aylis o reprocessamento dos eventos adiados com um wake explícito.

## Regressões da rodada 1
- FAB sem ação: **corrigido** (o ícone foi removido).
- Travamento: **não corrigido**. Agora acontece até antes do Cron.
- JWT (3 MÉDIOs e 3 BAIXOs), CPF/CNPJ com dígitos repetidos e Cron: **não verificados** por causa do travamento.

## Não testado
Tudo o que foi pedido, com exceção do item acima: Cron, JWT, CPF/CNPJ, Diagram e Ingest por caminho (pasta válida, inexistente, `~`, entre aspas, arquivo), Regex, Diff, Codificar, Hash (comparado com sha256sum), JSON/YAML, UUID, Senha, Códigos, Rede, RTSP, Etiquetas, paleta Ctrl+K, Esc, avisos de copiado, estados vazio e de erro, tema claro e escuro (Ctrl+Shift+L), editor de código, entradas enormes e Unicode.

## Sugestões de UX
- Antes da rodada 3: reproduzir localmente Ctrl+N seguido de qualquer `ui_get` e só liberar o QA quando o app sobreviver a uma navegação pelas 8 categorias via atalho, via paleta e via clique no rail.
