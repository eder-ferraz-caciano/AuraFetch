# QA às cegas: AuraFetch desktop (Aylis), 2026-12-17

Ambiente: app já em execução (`target/debug/aura_fetch`, branch feat/desktop-aylis), dirigido pelo servidor MCP de QA (`ui_*`) em 127.0.0.1:7360.
Resultado geral: **o teste foi interrompido**. O app parou de responder no meio da sessão (ver bug CRÍTICO). Só deu para testar a navegação, CPF/CNPJ e JWT.

## Primeira impressão
- O NavigationRail tem 8 destinos: Diagram, Ingest, RTSP, Rede, Texto e dados (Codificar, Hash, JSON/YAML, Diff, Regex), Geradores (UUID, Senha, Códigos), Validação (Documentos, JWT, Cron) e Etiquetas (ZPL/DPL).
- O rail tem um botão flutuante (FAB) com ícone "edit" e `on_fab` vazio: o botão aparece, mas não faz nada.
- O rótulo "Diagram" fica em inglês e o resto da interface em português.

## Bugs

### [CRÍTICO] O app para de responder (UI congelada para o MCP) depois de editar a expressão do Cron
- Onde: Validação > Cron
- Passos: 1. Navegar até Validação > aba Cron. 2. `ui_set frmCron.edtExpressao.text = "*/15 9-17 * * 1-5"`. 3. Ler `frmCron.lblDescricao`.
- Esperado: a descrição e as próximas execuções aparecem.
- Obtido: tanto o `ui_set` quanto todas as chamadas seguintes (inclusive `ui_forms`) devolvem "o app não respondeu a tempo" ou passam de 30 s. Esperei mais de 4 min e não houve recuperação. O processo continua vivo: a thread principal fica parada em `poll` com 0% de CPU, e a thread `aylis-mcp-conex` fica em `futex_do_wait`, esperando a resposta da thread principal. Não é um laço infinito: o tempo de CPU da thread principal não mudou. O log não mostra nenhum erro.
- Não consegui separar a causa: pode ser o handler do Cron ou o loop de eventos que deixou de acordar para os pedidos do MCP (por exemplo, janela ocultada ou minimizada). De qualquer forma, o app ficou inutilizável para automação. O app não foi reiniciado, conforme as restrições.
- Evidência: /tmp/claude-1000/s/589858393844/scratchpad/aurafetch-qa.log (sem erro; só mensagens "evento ... adiado: um handler do mesmo form está rodando"), estado das threads lido em /proc/<pid>/task/*/wchan.
- Provável causa: a investigar no despacho do MCP pela thread principal (aylis). A rotina `Cron::proximas` (rust/src/modulos/validacao/cron.rs:162) é limitada a 5 anos e não consome CPU, então provavelmente não é a culpada.

### [MÉDIO] JWT: um token inválido ou vazio deixa o cabeçalho, o payload e as datas do token anterior na tela
- Onde: Validação > JWT
- Passos: 1. Colar um JWT válido. 2. Trocar pelo texto `abc` (ou `a.b.c`, ou apagar tudo).
- Esperado: limpar os painéis Cabeçalho, Payload e Datas.
- Obtido: só a situação muda ("✖ O JWT precisa de 3 partes..."). Os painéis continuam mostrando o token anterior (John Doe, "Emitido em 2018-01-18"). Com o campo vazio, a situação fica em branco e os dados antigos continuam lá.
- Provável causa: rust/src/forms/validacao/jwt.rs:74-84 (`abrir` faz `return` sem limpar os memos).

### [MÉDIO] JWT: trocar o segredo apaga o payload que o usuário editou
- Onde: Validação > JWT > Assinar
- Passos: 1. Colar um token. 2. Editar o Payload (ex.: `{"sub":"ação","admin":true}`). 3. Digitar o segredo. 4. Clicar em Assinar.
- Esperado: assinar o payload editado, como diz o placeholder ("edite e clique em Assinar").
- Obtido: cada caractere digitado no segredo chama `abrir()`, que sobrescreve o Payload com o do token antigo. O token assinado sai com o payload antigo. Só funciona se o segredo for digitado antes de editar o payload (nessa ordem confirmei que a assinatura HS384 sai correta).
- Provável causa: rust/src/forms/validacao/jwt.rs:31-38 com 93-96 (`edtSegredo_change` → `abrir` → `memPayload.set_text`).

### [MÉDIO] JWT: um payload JSON inválido em Assinar não mostra erro visível e mantém "✔ Assinatura confere"
- Passos: segredo preenchido, Payload `{inválido`, clicar em Assinar.
- Obtido: o token não muda e a situação continua "✔ Assinatura confere com o segredo". O handler devolve `Err`, mas nenhum form, rótulo ou log mostra a mensagem. Pode ser um toast que o MCP não expõe; não confirmei.

### [BAIXO] JWT: `exp` não inteiro (ex.: `1e300`) aparece como "Sem exp: não vence"
- Obtido: o payload mostra `"exp": 1e+300`, mas as Datas dizem que não existe exp. Deveria avisar que o exp é inválido. O mesmo acontece com `"iat":"x"`, que é ignorado em silêncio.

### [BAIXO] JWT: `nbf` no futuro não é sinalizado
- `nbf` = 99999999999 aparece como "Vale a partir de: 5138-11-16", sem o aviso "ainda não vale".

### [BAIXO] JWT: o prefixo "Bearer " não é removido
- Ao colar `Bearer eyJ...`, o app dá "✖ O cabeçalho não é Base64 URL válido." É comum copiar o token com esse prefixo. Sugestão: removê-lo.

### [BAIXO] CPF com dígitos repetidos tem uma mensagem enganosa
- `111.111.111-11` aparece como "CPF com dígitos verificadores errados". Pela conta, os dígitos estão certos: o CPF é rejeitado por ter todos os dígitos iguais. A mensagem deveria dizer isso. O mesmo vale para `00.000.000/0000-00`.

### [BAIXO] FAB "edit" sem ação no NavigationRail
- `navFerramentas.on_fab` = null: o botão aparece e não faz nada.

## O que funcionou (resultados conferidos)
- CPF/CNPJ: 529.982.247-25 é válido e 529.982.247-24 é inválido. 11.222.333/0001-81 é válido e ...-80 é inválido. O CNPJ alfanumérico 12.ABC.345/01DE-35 é válido, o que está correto. Entradas curtas, vazias e com emoji são tratadas sem quebrar. O resumo "N de M válidos" está correto. Gerar CPF e Gerar CNPJ produzem documentos válidos.
- JWT: decodifica o token clássico do jwt.io (HS256) e confere com o segredo `your-256-bit-secret` (dá ✔, e com outro segredo dá ✖). Datas em UTC corretas (iat 1516239022 = 2018-01-18 01:30:22). `alg: none` é recusado com mensagem clara. O payload com Unicode e emoji decodifica direito. Assinar em HS384 gera um token que passa na conferência.
- Navegação entre as 8 categorias: OK.

## Não testado
Por causa do travamento: Cron (próximas execuções), Regex, Diff, Codificar, Hash, JSON/YAML, UUID, Senha, Códigos (QR e barras), Rede, RTSP (validação de URL e host inexistente), Etiquetas ZPL/DPL, textos enormes e duplo clique.
Também ficaram de fora Diagram e Ingest, que só abrem a pasta pelo seletor do sistema (não há campo de caminho), e tudo que depende de Copiar (área de transferência) ou de diálogos de salvar.

## Sugestões de UX
- No JWT, separar "decodificar" de "editar e assinar", ou pelo menos não sobrescrever o payload quando o usuário o tiver editado.
- Mostrar os erros dos handlers num rótulo de situação visível.
- Traduzir "Diagram" ou padronizar os nomes das ferramentas.
- Remover o FAB "edit" ou dar uma ação a ele.
