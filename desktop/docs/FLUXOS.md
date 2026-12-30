# Fluxos — diagrama de banco focado em fluxo

Ferramenta do AuraFetch desktop (trilho → **Fluxos**). Implementação própria; a UX se
inspira no ChartDB, mas nenhum código dele foi usado (ChartDB é AGPL-3.0).

## O que faz
- **Projetos** (ex.: "Manejo Animal") com **tabelas** (campos com PK, FK, tipo, nulo, default,
  descrição; índices), **ações** (ex.: "Cadastrar novo animal") com as **operações** por tabela
  e campo (INSERT, UPDATE, SELECT, DELETE) e **fluxos** (ex.: "ATF") com os **passos** na ordem.
- **Visões**: diagrama completo (ações + tabelas), tabelas, todos os fluxos e um fluxo só (com
  apenas as tabelas que ele toca). Layout por visão gravado no SQLite (arrastar grava ao soltar).
- **Interação**: hover num campo FK destaca a ligação e as tabelas ligadas e esmaece o resto;
  clique na tabela abre os detalhes; clique numa ação mostra o que ela faz por tabela/campo com
  cor e letra por operação (I verde, U âmbar, S azul, D vermelho); passo a passo (Anterior,
  Próximo, Tocar; PageUp/PageDown) com animação; zoom (roda, + / -, 0 enquadra) e pan.
- **Linhas**: roteamento ortogonal que nunca passa por dentro de um card (com folga de 14 px),
  evita trechos já usados por outras linhas e tem uma cor por relação (paleta Okabe-Ito/Paul Tol;
  passou de 10 relações, o traço muda).
- **Propostas**: "como está × como vai ficar" lado a lado ou sobreposto; tabela nova em verde,
  campo que sai riscado em vermelho, alterado em amarelo; Aceitar (aplica numa transação) ou
  Recusar. Aceitar e recusar vão para a auditoria.
- **Importar** tabelas reais de PostgreSQL ou MySQL pelo `catalogo::ler` do Banco de dados (sessão
  só leitura); a senha não é gravada.
- **Seed**: "Manejo Animal (exemplo)", dados fictícios, criado quando o banco está vazio.

## Onde está
| Caminho | O quê |
|---|---|
| `forms/fluxos/fluxos.json`, `rust/src/forms/fluxos/fluxos.rs` | a tela |
| `rust/src/modulos/fluxos/dados/` | SQLite (`fluxos.db` na pasta de dados do app), um módulo por assunto, SQL com parâmetros |
| `rust/src/modulos/fluxos/roteamento.rs` | roteador ortogonal (grafo de visibilidade + A*) e os testes com layouts aleatórios |
| `rust/src/modulos/fluxos/visoes.rs` | visão → cena (nós, layout automático, ligações roteadas) |
| `rust/src/modulos/fluxos/canvas.rs` | o componente `CanvasFluxos` |
| `rust/src/modulos/fluxos/comparar.rs` | comparação de propostas |
| `rust/src/modulos/fluxos/mcp.rs` | o MCP da ferramenta |

## Áreas
Retângulos nomeados que agrupam tabelas (como as layers do MySQL Workbench), pensados sobretudo
para o diagrama de tabelas completo.
- **Persistência (decisão):** a área é **do projeto** — nome, cor, área-mãe, se está recolhida e
  quem pertence (`area` + `tabela.area_id`, esquema v2) — porque pertencer a uma área é um fato
  do modelo, igual em todas as visões, e é o que propostas e MCP mudam. O **retângulo é de cada
  visão**: fica no `layout` como o nó `r:<id>` com o estilo `largura,altura` (o mesmo lugar das
  posições dos cards). Sem retângulo gravado, a área abraça os cards dela.
- **Pertencer:** soltar o card dentro de uma área põe nela (a mais funda que contém o meio do
  card); soltar fora tira. Na aba Tabelas, a lista mostra as tabelas por área (Ctrl+clique escolhe
  várias) e "Enviar escolhidas" leva para a área do combo (o card vai para dentro dela no desenho).
  Área solta dentro de outra vira filha (aninhada); a mãe não pode ser a própria nem uma filha.
- **Desenho:** fundo translúcido, borda e a faixa do título com o nome e a contagem. Arrasta pelo
  título (leva junto os cards e as áreas de dentro), o canto de baixo à direita muda o tamanho, a
  seta recolhe. Recolhida, a área vira um card com o nome e a contagem, e as ligações das tabelas
  dela passam a apontar para esse card (uma só por par).
- **Linhas:** continuam sem passar por baixo das tabelas; podem atravessar áreas, mas a faixa do
  título é obstáculo (nunca fica coberta).
- **Filtro:** o combo "Todas as áreas / Só: X" mostra só a área X e as filhas (na visão mista,
  só as ações que tocam essas tabelas).
- **Propostas:** `nova_area` (`area`, `cor`, `pai`), `mover_tabela` (`tabela`, `area`; vazio tira
  de área) e `nova_tabela` com `area`. No diff, a área nova tem contorno verde e "(nova)", e a
  tabela que muda de área fica amarela; o detalhe da proposta diz "área de X: A → B".
- **Seed:** Cadastros, Movimentação e Auditoria (com a tabela `auditoria_evento`).

## Importar JSON (projeto descrito)
Com outro projeto aberto, a tela pergunta para onde vai: o projeto do arquivo, o aberto ou
nenhum (no modo QA, `arquivo` ou `aberto` no campo de QA). Toda importação pela tela (banco ou
JSON) entra na auditoria com origem `ui`.

`modulos/fluxos/importar_json.rs` lê `{"aurafetch_fluxos": 1, "projeto", "areas", "tabelas",
"acoes", "fluxos"}` (formato em `rust/tests/dados/manejo-fluxos.json`). Feito para juntar com o
schema real: primeiro o catálogo (aba Importar, banco de verdade) traz tabelas e campos; depois o
JSON põe as áreas, as descrições, as ações com as operações por campo e os fluxos. A tabela que
não existe no projeto só entra se o JSON trouxer os campos. Tudo é conferido antes (tabela,
campo, área, ação de cada passo, nomes repetidos) e gravado numa transação: com um problema,
nada muda e a mensagem lista até 20. Ação ou fluxo com o mesmo nome é trocado (reimportar
atualiza).

### Caso real: "Manejo Animal"
O projeto do `manejo-animais`: as 45 migrações aplicadas num PostgreSQL descartável (tmpfs, sem
fsync, só 127.0.0.1, senha aleatória, removido no fim), lido pelo catálogo — 41 tabelas — e o
JSON com 4 áreas (Cadastros, Estoque, Financeiro, Manejo), 41 ações e 12 fluxos (Compra / IATF? (nome a confirmar),
Trato, Remédio, Estoque, Ordem de compra, Precificação, Rateio, Fechamento mensal, Venda de
animais, Reprodução IATF, Leite, Rebanho). Teste: `rust/tests/fluxos_manejo.rs`.

## Desempenho
O roteador pré-calcula, uma vez por desenho, os pontos e trechos livres da grade (com as pontas
de todas as portas) e o uso dos trechos; o A* consulta vetores, não os obstáculos. No arrasto só
as linhas do que se move são refeitas; ao soltar, todas (com as pistas). Manejo, build release:
visão mista (82 nós, 188 ligações) ~0,9 s; tabelas (41, 101) ~0,2 s; fluxos e um fluxo < 0,2 s.

## MCP
- **Desligado por padrão** (`config.mcp_ligado` no SQLite; a aba MCP da tela liga).
- **Transporte**: stdio, `aura_fetch --mcp-fluxos [--banco arquivo.db]` (a aba MCP mostra o
  comando com o arquivo que ela liga; o executável sai com erro se estiver desligado).
  Sem rede; o transporte 127.0.0.1 fica para o servidor geral do AuraFetch.
- **Ferramentas**: `listar_projetos`, `ler_projeto`, `listar_visoes`, `ler_visao`, `listar_fluxos`,
  `ler_fluxo`, `listar_acoes`, `ler_acao`, `listar_propostas`, `criar_rascunho`, `editar_rascunho`,
  `listar_areas`, `propor_areas` (áreas novas e tabelas que mudam de área, como proposta) e
  `propor_mudanca`. `ler_visao` aceita `area` (o filtro) e devolve as áreas da visão. Nada é aplicado direto: só a tela aceita. Toda chamada (com o resultado ou o
  erro) vai para a tabela `auditoria`.
- **Ponto de integração com o servidor MCP geral do AuraFetch** (outra sessão vai criar): use
  `modulos::fluxos::mcp::Nucleo` — `Nucleo::novo(Banco::abrir(&Banco::caminho_padrao()?)?)` e
  `nucleo.chamar(nome, args_json) -> Result<Value, String>` para cada ferramenta de
  `mcp::FERRAMENTAS` (nome, descrição). O `Nucleo` já confere o liga/desliga e grava a auditoria;
  o servidor geral só registra as ferramentas e repassa. O `ServidorFluxos` (rmcp) continua
  servindo o stdio sozinho.

## Supply chain (rmcp)
- `rmcp = "=3.17.1"` (versão travada), `default-features = false`, features `server`, `macros`,
  `transport-io` (sem HTTP, sem auth, sem reqwest). Licença Apache-2.0, repositório oficial
  `modelcontextprotocol/rust-sdk`.
- Sem download: as crates já estavam no cache local do cargo; build com `--offline`. O SHA-256 dos
  `.crate` de `rmcp` e `rmcp-macros` confere com o `Cargo.lock`.
- Dependências novas no lock: `darling*`, `dyn-clone`, `futures`, `futures-executor`,
  `ident_case`, `jiff*`, `pastey`, `ref-cast*`, `schemars` 1.2, `schemars_derive`,
  `serde_derive_internals`, `strsim`, `tokio-macros`, `unicode-general-category` — todas de
  autores conhecidos do ecossistema. `cargo audit`/`cargo deny` não estão instalados (pedem
  download): rodar quando o Eder liberar.

## QA
O MCP de QA do app (`--features qa`, `AURAFETCH_QA_TOKEN`) ganhou `qa_fluxos`: estado do
diagrama e as ações `clicar`, `hover` (no + campo), `sair`, `arrastar`, `mover_area`,
`tamanho_area` e `alternar` (o canvas não é acessível pelos cliques comuns). Com `AURAFETCH_QA`, o
campo de QA responde os diálogos (o nome num pedido de nome; `sim` confirma), que abrem em janela
própria fora do alcance do QA.
