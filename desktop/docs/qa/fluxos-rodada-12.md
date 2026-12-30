# QA Fluxos — rodada 12 (confirmação)

Teste às cegas pelo MCP de QA (ui_*, qa_fluxos, qa_captura) e pelo binário stdio (`--mcp-fluxos --banco …`). Evidências em `docs/qa/evidencias-fluxos-r12/`.

**Contagem:** 0 CRÍTICO · 0 ALTO · 0 MÉDIO · 1 BAIXO.

## Estado inicial
- Nenhum projeto "QA12…" sobrando da tentativa anterior.
- "Manejo Animal" (real) confere: 41 tabelas, 4 áreas (Cadastros, Estoque, Financeiro, Manejo), 41 ações, 12 fluxos, 188 ligações. Não foi alterado (no fim, mesmos números).

## Reteste dos BAIXOs da r11
| Bug r11 | Resultado |
|---|---|
| "Limpar" no passo a passo desabilita Próximo/Tocar | **Corrigido.** Visão "Fluxo: ATF" → Próximo (passo 1) → Limpar: texto volta a "Fluxo ATF: tudo o que faz, em 4 passo(s)…", Próximo e Tocar habilitados, Anterior desabilitado; Próximo de novo vai ao passo 1, Tocar anda (passo 3 após 2 s). (01-limpar-passo.png) |
| Import JSON recusado enche a barra de status | **Corrigido.** `qa3/caixa.json` com "aberto": status em uma linha, "O JSON tem 454 problema(s); nada foi importado: (lista completa na aba Importar)"; a lista completa fica só na aba Importar. A 820 px o rótulo tem 22 px e o diagrama mantém ~475 px. (02-import-recusado-820.png) |

## NOVO: import de PostgreSQL real
Projeto novo "QA12 Fazenda", 127.0.0.1:55433, banco fazenda, usuário postgres.
- Senha errada: "O banco recusou o usuário ou a senha." (status e aba). Claro.
- Porta fechada (55499): "O servidor recusou a conexão nessa porta (ele está no ar? a porta é essa?)." Claro.
- Senha certa: "Importadas: 6 tabela(s) nova(s), 0 atualizada(s)." — raca, lote, animal, pesagem, vacina, aplicacao_vacina; campos com tipos, nulo (`?`), PK e default `nextval`.
- Ligações: 5 FKs corretas no diagrama (animal→raca, animal→lote, pesagem→animal, aplicacao_vacina→animal, aplicacao_vacina→vacina); hover/clique destacam a ligação certa. (03-pg-diagrama.png)
- Índice: `pesagem_animal (animal_id, data)` aparece no detalhe de pesagem ("1 índice(s)") e no editor de índices.
- Reimport: "Importadas: 0 tabela(s) nova(s), 6 atualizada(s)." OK.
- Auditoria: as duas importações entraram (`ui · importar_banco · projeto 3 · …`). (04-auditoria-pg.png)
- Senha: não aparece em tela, no estado do diagrama nem na auditoria (busca textual da senha deu zero); o campo de senha fica vazio depois de apagar o projeto.
- Projeto QA12 apagado no fim ("Projeto apagado.").

## Bugs

### [BAIXO] Auditoria do import por banco não diz o nome do projeto nem registra falhas
- Onde: aba MCP → Auditoria, depois de "Importar tabelas" (PostgreSQL).
- Passos: 1. Criar projeto "QA12 Fazenda". 2. Importar com senha errada, porta fechada e depois certa. 3. Atualizar a auditoria.
- Esperado: entrada com o nome do projeto (como o `importar_json`, que mostra "Manejo Animal (exemplo) ← arquivo") e, de preferência, as tentativas recusadas.
- Obtido: só "importar_banco · projeto 3 · Importadas: …"; depois de apagar o projeto, não há como saber qual era. As duas tentativas que falharam não aparecem.
- Evidência: 04-auditoria-pg.png.

## Regressão (ok)
- Visões: Tabelas (14 ligações), Todos os fluxos ("6 passo(s) de 2 fluxo(s)"), Fluxo: Venda, Diagrama completo (30 ligações após aceitar a proposta).
- Hover em `animal.raca_id`: ligação 0, nós animal/raca; `sair` limpa. Clique em raca: detalhe com "Referenciada por: animal" e "Usada por".
- Busca: "brinco" → 1 card; "zzz😀" → nenhum; limpar → "Busca limpa."
- Áreas: criar ("QA12 Área ç", acento ok), redimensionar 700×400 e encolher (para no mínimo 180×90), apagar ("Área apagada…").
- Propostas por stdio (nova_tabela e novo_campo): Lado a lado (05-proposta-lado.png), Sobreposta (11 tabelas/30 ligações), aceitar #1 ("o schema foi atualizado"), recusar #2.
- Import JSON com o real aberto e arquivo do exemplo: pergunta com os dois nomes; "talvez" repete; "arquivo" importa no exemplo (1 área) e troca para ele; o real não mudou.
- MCP: ligar (comando com --banco), stdio initialize, tools/list (14), listar_projetos, `lixo {` → -32700, método desconhecido → -32601, auditoria com as chamadas mcp; desligar → binário sai com código 2 e mensagem clara.
- Tema claro a 820 px: barra em 3 linhas, abas e botões legíveis. (06-claro-820.png)

## Estado final
Real intacto, exemplo recriado (3 áreas), MCP desligado, tema escuro, janela 1200, projeto QA12 apagado.

## Não testado
- MySQL; Postgres com SSL/schemas além de `public`; banco grande.
- Diálogos reais (sem modo QA), zoom por roda, foco por Tab, arrasto real com mouse.
- Comparação do schema com o banco por psql (não há psql na máquina; conferi pelos nomes esperados).

## Sugestões de UX
1. A lista de propostas ainda não se atualiza sozinha quando o MCP cria propostas (só ao trocar de projeto).
2. Mostrar os índices também no card do diagrama (hoje só no detalhe).
3. No status de import recusado, o ":" antes de "(lista completa…)" fica sobrando.
