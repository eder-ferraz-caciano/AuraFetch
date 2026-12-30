# Servidor MCP do AuraFetch

Um assistente de IA (Claude Desktop, Claude Code ou outro cliente MCP) pode **ler** a coleção
do AuraFetch e **propor** o envio de uma requisição. Nada é enviado pelo MCP: a proposta aparece
na tela, na barra de confirmação, e só é enviada se você clicar em **Enviar**. Em produção, o
assistente nem propõe.

## Ligar e conectar
1. No AuraFetch, abra o workspace, aba **Assistente**, e marque o interruptor. Ele vem
   **desligado**, e desligado toda chamada é recusada e anotada.
2. No cliente MCP:
   ```json
   { "mcpServers": { "aurafetch": { "command": "aura_fetch", "args": ["--mcp"] } } }
   ```
   O transporte é só **stdio**: `aura_fetch --mcp` é um processo sem janela, filho do cliente.
   Não abre porta.

## Ferramentas

| Ferramenta | Faz | Argumentos |
|---|---|---|
| `listar_workspaces` | Os workspaces: id, nome, quantas requisições e ambientes | — |
| `arvore` | Pastas e requisições de um workspace (id, nome, método, URL) | `workspace_id` |
| `requisicao` | Método, URL, query, headers, corpo, tipo de auth, ambiente e se é produção (valores ocultos: veja Segredos) | `requisicao_id` |
| `ambientes` | Os ambientes (marca de produção, o ativo) e as globais: só o nome de cada variável e se é secreta | `workspace_id` |
| `historico` | Os últimos envios | `workspace_id`, `limite` (1–200, padrão 50) |
| `propor_envio` | **Só propõe:** põe o pedido na fila; recusado em produção | `requisicao_id`, `motivo` (até 500) |

Os argumentos são estritos: campo desconhecido, tipo errado, texto acima de 600 caracteres,
`limite` fora de 1–200 ou `motivo` acima de 500 é recusado.

## Modelo de segurança
- **Nada é enviado pelo MCP:**
  - nenhuma ferramenta usa a rede;
  - o processo `--mcp` não abre o cofre de senhas (lê a coleção do disco, onde os segredos não
    estão);
  - quem envia é a tela, pelo mesmo caminho do botão Enviar.
- **Proposta não é ordem:**
  - A tela mostra o que **ela** vai enviar (nome, método e URL da requisição na coleção dela) e,
    à parte, o motivo do assistente, marcado como texto de fora.
  - Ao confirmar, a tela confere de novo: se a requisição sumiu ou o ambiente virou produção,
    nada é enviado.
  - A fila tem no máximo 20 propostas, com trava (flock) para valer também em chamadas ao mesmo
    tempo. A mesma requisição proposta várias vezes vira um arquivo
    só, porque o nome do arquivo é o começo (32 hex) do sha256 do id.
  - Cada proposta é um arquivo 0600, numa pasta 0700. A tela tira o arquivo ao enviar ou recusar.
  - **A tela não confia no arquivo:**
    - conteúdo que não confere com o nome, JSON quebrado, link simbólico ou arquivo acima de 8 KB
      é descartado e anotado;
    - uma proposta de produção escrita à mão na fila também é descartada.
  - Com o MCP desligado, a fila não é lida.
- **Produção:** o ambiente que vale para a requisição (dela, da pasta ou o ativo) com a marca de
  produção, ou (para o MCP, mesmo marcado como não-produção) com prod, produ ou prd no nome. A comparação ignora caracteres invisíveis, letras de
  largura total (NFKC) e letras cirílicas ou gregas que imitam as latinas (`prоd`). `propor_envio` recusa, e a tela
  descarta.
- **Interruptor:**
  - Só a tela liga e desliga, e cada mudança vai para o registro.
  - O `mcp.json` só liga com exatamente `{"ligado": true}`: chave repetida, campo a mais, lista
    ou outro valor deixam o MCP desligado.
  - Com a ferramenta HTTP do AuraFetch aberta, uma mudança no arquivo feita por outro programa é
    desfeita em até 2 s, com aviso e registro. As propostas também só aparecem com ela aberta.
  - Limite honesto: com o app fechado, um programa do seu usuário pode mudar o arquivo.
- **Prompt injection:**
  - Todo texto da coleção (nomes, URLs, headers, corpo, histórico) sai como
    `{"texto_nao_confiavel": "..."}`, e toda resposta abre com o aviso de que são dados.
  - Caracteres de controle e marcas de direção (U+202E e parecidas) são tirados.
- **Segredos: negar por padrão.** Nos dados estruturados, o MCP não tenta adivinhar o que é
  segredo: esconde tudo e mostra só o que está numa lista curta de nomes inofensivos.
  - **Variáveis** (de ambiente e globais): só o nome e se é secreta, nunca o valor.
  - **Headers, query, campos de form e chaves JSON:** o valor sai `[oculto]`, salvo quando o
    nome tem uma regra **positiva** e o valor casa com ela. Nome sem regra não está na lista, e
    o valor nunca aparece. Valor com `%`, ou que a heurística reconheceria como segredo, sai
    sempre oculto.

    | Nomes | O valor só aparece se |
    |---|---|
    | `page`, `pagina`, `limit`, `limite`, `offset`, `per_page`, `page_size` | só dígitos, até 6 (texto ou número no JSON) |
    | `sort`, `order`, `fields`, `lang`, `format` | lista (até 8, por vírgula) de identificadores (letras e `_`, até 2 dígitos no fim, opcional `-` antes e `:asc`/`:desc` depois) ou tags de idioma (`pt-BR`) |
    | `Content-Type`, `Accept` | tipo MIME de tipo conhecido (application, text, image, audio, video, multipart, font, model, message) e subtipo simples (até 2 dígitos), só com `charset` conhecido (utf-8, iso-8859-1...) e `q`; `boundary` aparece como `[oculto]` |
    | `Accept-Encoding` | a primeira codificação, se for gzip, deflate, br, zstd, identity ou compress |
    | `User-Agent` | o primeiro `produto/versão` (`curl/8.5.0`), com produto só de letras e versão só de dígitos e pontos |

    Em todas, um valor que comece com prefixo de token conhecido (`ghp_`, `sk_live_`, `xoxb-`...)
    sai oculto. Na query, só a primeira ocorrência de um nome decide: as repetidas saem ocultas.

    O nome precisa ser o ASCII exato (sem diferença de maiúsculas): com invisível, homóglifo ou
    percent, não tem regra.
  - **URL** (na requisição, na árvore, no histórico e na tela de proposta): montada de novo a
    partir do parse, também negando por padrão:
    - sai só `esquema://host[:porta]/caminho` (esquemas http, https, ws e wss);
    - na query, o valor aparece só se casar com a regra do nome (tabela acima), e só na primeira
      vez que o nome aparece; os outros saem `nome=[oculto]`;
    - um segmento do caminho com `%` só aparece se, decodificado, for simples (letras, dígitos,
      `-_.~` e espaço);
    - parâmetro de caminho depois de `;` (`;jsessionid=...`) sai `;[oculto]`;
    - usuário, senha e fragmento (`#...`) nunca saem;
    - um segmento do caminho com cara de segredo (mais de 20 caracteres de base64 ou hex) vira
      `[oculto]`;
    - `{{variavel}}` no começo ou num segmento continua visível, se o nome for curto e não
      parecer segredo;
    - se o parse falhar, o esquema for outro, ou a URL pronta ainda tiver `@` (de qualquer largura),
      `\`, controle ou invisível, aparece só `[url oculta]`.
  - **Corpo JSON:** sai só a forma (as chaves e os tipos); todo texto e número vira `[oculto]`,
    salvo sob um nome da lista.
  - **Auth:** só o tipo (bearer, basic...).
  - **Texto livre** (corpo de texto, XML ou GraphQL, JSON inválido, nomes, motivo das propostas e
    o registro de auditoria): cortado (4 KB no corpo) e passado por uma heurística de **melhor
    esforço**, com o aviso `corpo_aviso` na resposta. A heurística oculta:
    - o valor depois de rótulos como `token=`, `senha:`, `<password>`, "senha é";
    - o resto da linha depois de `Authorization:` ou `Cookie:`;
    - o que vem depois de `Bearer`, `Basic` e `Digest`;
    - tokens com prefixo conhecido (`ghp_`, `sk_live_`, JWT...);
    - blocos PEM;
    - cartões (Luhn) e CPF válido.

    Um segredo solto, sem rótulo e sem formato conhecido, pode passar. Guarde segredos em
    variáveis **secretas**: elas nunca saem.
- **Auditoria:**
  - cada chamada vira uma linha JSON em `<pasta de dados>/mcp-auditoria.log`, aberto com
    O_APPEND, O_NOFOLLOW e permissão 0600;
  - entram as recusadas (desligado, argumento errado) e o que a tela fez com cada proposta
    (mostrada, recusada, aceita, descartada);
  - se o registro não puder ser gravado, a resposta é recusada;
  - nenhuma ferramenta lê ou apaga o registro;
  - a aba Assistente mostra as últimas 50 linhas;
  - limite honesto: é um arquivo do seu usuário. Para travar, rode você mesmo
    `sudo chattr +a <arquivo>`.

## Limitações conhecidas (texto livre)
A heurística do texto livre é melhor esforço. Hoje deixa passar, por exemplo:
- CPF só com dígitos;
- `Bearer` com token curto (menos de 8 caracteres);
- uma frase entre aspas depois da primeira palavra do valor;
- um token em atributo XML.

Nos dados estruturados nada disso vale: lá tudo fora da lista é oculto.

Outras limitações conhecidas (QA às cegas, rodada 11):
- as regras positivas aceitam um vocabulário de propósito: um identificador só de letras
  (`nomesecreto` em `sort`) ou um subtipo MIME simples aparece, mesmo que o usuário o tenha
  usado como segredo;
- produção pelo nome é por substring: `pr-od` ou `p_r_o_d` não contam, e `reproduzir` conta (erra
  para o lado seguro);
- um nome de header com caractere invisível aparece sem o invisível (o valor fica oculto);
- no registro de auditoria, um valor oculto entre colchetes pode aparecer como `[oculto]]`.

## QA: HTTP em 127.0.0.1 (só no build de teste)
Só com `cargo build --features qa`, que nunca entra no app publicado:
`AURAFETCH_QA_TOKEN=<16+ caracteres> aura_fetch --mcp-http-qa <porta>`.
- `GET /ferramentas` e `POST /chamar` com `{"nome": ..., "argumentos": {...}}`;
- `Authorization: Bearer <token>`, comparado em tempo constante;
- só escuta em 127.0.0.1; corpo até 64 KB;
- confere o `Host` (só `127.0.0.1:<porta>` ou `localhost:<porta>`; senão 421);
- passa pelas mesmas regras: interruptor, auditoria e redação.

## Biblioteca: `rmcp`

| Item | Verificado |
|---|---|
| Crate | `rmcp` 3.17.1, o SDK oficial em Rust do Model Context Protocol |
| Repositório | https://github.com/modelcontextprotocol/rust-sdk |
| Licença | Apache-2.0 |
| Origem | Já estava no cache do cargo (`--offline`), na mesma versão e com as mesmas features que o Muralha usa e já revisou |
| Features | `server` e `transport-io`, sem `default-features`: sem HTTP, sem OAuth, sem macros |
| Lockfile | As 19 entradas novas do `Cargo.lock` têm versão e checksum idênticos às do `Cargo.lock` do Muralha |

Dependências novas no lock: `rmcp`, `schemars`, `schemars_derive`, `serde_derive_internals`,
`futures`, `futures-channel`, `futures-executor`, `tokio-util`, `tokio-macros`, `mio`,
`socket2`, `jiff`, `jiff-core`, `jiff-static`, `dyn-clone`, `ref-cast`, `ref-cast-impl`,
`unicode-normalization` e `unicode-general-category`. O `tokio` já estava na árvore e ganhou as
features `rt` e `io-std`.

## Arquivos (na pasta de dados do AuraFetch)

| Arquivo | Conteúdo |
|---|---|
| `mcp.json` | `{"ligado": false}`; só a tela grava |
| `mcp-auditoria.log` | Uma linha JSON por chamada |
| `mcp-propostas/<id>.json` | As propostas pendentes |
