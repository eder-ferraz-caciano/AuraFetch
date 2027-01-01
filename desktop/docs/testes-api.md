# Testes de API

O AuraFetch roda suítes de testes de API escritas em YAML (ou JSON), na tela **Testes de API** ou no terminal, sem abrir a janela. As suítes ficam no repositório do projeto testado, ao lado do código, e vão para o git junto com os snapshots.

```bash
aura_fetch testar testes-api/ --ambiente dev --junit relatorio.xml
```

Códigos de saída: `0` tudo passou · `1` algo falhou · `2` comando ou suíte inválidos.

## A suíte

```yaml
nome: Animais
variaveis:
    brinco: "QA-{{$aleatorio}}"        # resolvida uma vez: vale o mesmo em todos os casos
ambientes:
    dev:     { base: http://127.0.0.1:3333, senha: env:MANEJO_SENHA }
    homolog: { base: https://homolog.exemplo.dev, senha: chaveiro:manejo-homolog }
antes:                                # preparo: falhou, os casos são pulados
    - nome: Login
      pedido: { metodo: POST, url: "{{base}}/auth/entrar", corpo: { email: ana@x, senha: "{{senha}}" } }
      espera: { status: 200 }
      extrair: { token: $.token }      # vale para os casos seguintes
casos:
    - nome: Lista
      pedido:
          url: "{{base}}/animais"
          query: { busca: "{{brinco}}" }
          headers: { Authorization: "Bearer {{token}}" }
      espera:
          status: 2xx
depois:                               # limpeza: roda mesmo com falha
    - nome: Apaga
      pedido: { metodo: DELETE, url: "{{base}}/animais/{{animal}}", headers: { Authorization: "Bearer {{token}}" } }
```

O exemplo completo, que roda contra a API do manejo-animais, está em [exemplos/testes-api/manejo-animais.yaml](exemplos/testes-api/manejo-animais.yaml).

### Pedido

| Campo | |
|---|---|
| `metodo` | GET (padrão), POST, PUT, PATCH, DELETE… |
| `url` | aceita `{{variaveis}}`; o valor é codificado pelo lugar: no começo (`{{base}}`, host) vai como está, no caminho e na query é codificado (`a&b` não quebra a URL). No caminho, a `/` do valor vai crua: `{{seg}}` = `a/b` vira dois segmentos (`/itens/a/b`), então um id com `/` muda a rota; na query, a `/` é codificada (`%2F`) |
| `headers`, `query` | mapas nome → valor |
| `corpo` | objeto ou lista vira JSON (com `Content-Type`); texto vai como está. Com `Content-Type: application/x-www-form-urlencoded`, o valor de cada `{{variavel}}` é codificado depois da troca (`a&b=c` não quebra o form) |
| `multipart` | corpo multipart/form-data: lista de `{ nome, valor }` (texto) e `{ nome, arquivo }` (caminho absoluto ou relativo à pasta da suíte); não vai junto com `corpo` |
| `prazo_ms` | prazo da requisição (padrão 30 000) |

### O que se espera (`espera`)

| Campo | Exemplo |
|---|---|
| `status` | `200`, `"2xx"`, `"200-299"`, `[200, 204]`. Sem `status`, 4xx e 5xx contam como falha (escreva `status: 404` se for o esperado) |
| `tempo_max_ms` | `800` |
| `headers` | `Content-Type: application/json` (exato), `{ contem: json }`, `{ regex: '^W/' }`, `{ existe: false }` |
| `corpo_parcial` | o JSON da resposta contém este (objetos em parte) |
| `corpo_igual` | o JSON da resposta é exatamente este |
| `corpo_contem` | o corpo (texto) contém o trecho |
| `json` | lista de regras `{ caminho: $.a[0].b, <comparador>: valor }` |
| `esquema` | JSON Schema: type, required, properties, additionalProperties, items, enum, const, minimum/maximum, minLength/maxLength, minItems/maxItems, pattern, format (email, uuid, date, date-time), nullable, anyOf/oneOf/allOf |
| `snapshot` | `true`: a primeira execução grava `__snapshots__/<suíte>/<caso>.json`; as seguintes comparam (id, token e datas ficam de fora) |

Comparadores do `json` (um por regra): `igual`, `diferente`, `maior`, `menor`, `contem` (texto, item de lista ou parte de objeto), `regex`, `existe`, `tipo` (string, number, integer, boolean, object, array, null) e `tamanho`. O esperado também aceita `{{variaveis}}`.

Em YAML de uma linha (`{ ... }`), ponha entre aspas o caminho que tem colchetes: `{ caminho: "$.itens[0].id", igual: 7 }`.

### Extrair

`extrair: { variavel: origem }`, em que a origem é um caminho JSON (`$.token`), `header:Location` ou `status`. Uma extração que não acha o valor vira uma falha do caso, e o próximo caso não falha sem explicação.

### Variáveis e segredos

A ordem é: as `variaveis` da suíte, depois as do ambiente (o ambiente vence), depois as extraídas. Valores especiais:

- `chaveiro:nome` lê o segredo do chaveiro do sistema. Para guardar: `echo -n valor | aura_fetch segredo nome`, ou o botão **Segredo** da tela.
- `env:NOME` lê a variável de ambiente (é o caminho para o CI).
- `{{$uuid}}`, `{{$aleatorio}}` (6 dígitos), `{{$timestamp}}`, `{{$hoje}}` e `{{$agora}}`.

Os segredos, os headers `Authorization`/`Cookie` e as variáveis extraídas com token/senha no nome aparecem como `•••` nos relatórios e no histórico. A máscara acha o segredo também codificado (JSON, HTML, URL, base64), com até 4 camadas misturadas (ex.: HTML de JSON de HTML); com mais camadas que isso, ele pode aparecer.

## Rodar

| Opção | |
|---|---|
| `-a, --ambiente NOME` | o ambiente |
| `-c, --caso NOME` | só um caso (o preparo e a limpeza rodam) |
| `-p, --paralelo N` | até N suítes ao mesmo tempo (dentro da suíte a ordem é a do arquivo) |
| `-f, --parar-na-falha` | para na primeira falha (a limpeza roda) |
| `--atualizar-snapshots` | aceita as respostas de agora |
| `--html ARQUIVO`, `--junit ARQUIVO` | relatórios |
| `--sem-cores`, `--sem-historico` | |

No GitHub Actions:

```yaml
- run: aura_fetch testar testes-api/ --ambiente dev --junit relatorio.xml
  env: { MANEJO_SENHA: "${{ secrets.MANEJO_SENHA }}" }
```

No Windows, use `aura_fetch_cli testar ...` e `aura_fetch_cli segredo NOME`: o `aura_fetch` publicado não tem console, então o terminal não mostra a saída nem espera o código de saída (um CI ficaria verde com teste falhando).

## Criar casos depressa

Na tela **Testes de API**, **Importar** aceita OpenAPI/Swagger (um caso por operação, com o status, o esquema da resposta e os parâmetros de query; o exemplo de um parâmetro de caminho vira variável), coleções Postman (com o bloco `variable`), export do Insomnia v4 (pastas, ambientes, form e JSON) e curl; parâmetros de header do OpenAPI também entram. Os segredos viram `{{variaveis}}` como no Virar teste (variável do Postman ou do ambiente com nome secreto fica sem valor, para vir do chaveiro; um valor diferente com o mesmo nome vira `senha_2`), e o que falta preencher para rodar aparece no editor e na `descricao` da suíte. Na tela HTTP, **Virar teste** copia um caso feito da última resposta: o status exato, o tempo com folga e o esquema inferido do JSON. Valores secretos do pedido (Authorization, headers, parâmetros da query, inclusive os escritos na URL, e campos do corpo JSON em qualquer nível ou form-urlencoded com token, senha, password, secret, key, cookie… no nome) viram variáveis (`{{token}}`, `{{x_api_key}}`) e um aviso diz qual campo virou qual variável: defina-as no ambiente, de preferência com `chaveiro:`. Um corpo form-data vira `multipart` (com o arquivo pelo caminho).

No editor de YAML, o Tab insere tabulação; **Esc e depois Tab** leva o foco ao próximo controle, e **Ctrl+M** liga o modo em que o Tab sempre troca de controle. Com mudança não salva, trocar de suíte, Importar, Abrir pasta e Suíte nova perguntam **Salvar / Descartar / Cancelar** (o texto só é gravado no arquivo de onde veio); fechar a janela também pergunta. O texto não salvo fica num rascunho na pasta de dados: se o app morrer, a suíte reabre com ele ("Rascunho recuperado"). Ao reabrir o app, a suíte com rascunho abre direto, com o aviso "Há rascunho não salvo". O rascunho guarda a impressão do arquivo de onde partiu: se o disco mudou depois (git pull com o app fechado), a tela pergunta Manter rascunho, Usar o disco ou Comparar. O rascunho é gravado só para o dono (600), porque pode ter segredo digitado. Se o arquivo de um rascunho sumiu com o app fechado (outra branch, renomeado), abrir a pasta pergunta: Recuperar (grava como suíte nova), Descartar ou Depois; nenhum rascunho é apagado sem resposta. Enquanto a barra pergunta algo, o Salvar fica desabilitado. Espaços no fim também contam como mudança. Se a suíte aberta for apagada ou renomeada por fora com o editor sujo, a tela pergunta Salvar como novo, Seguir o novo nome (ou Descartar) ou Cancelar; limpa, só avisa. Se outro programa mudar o arquivo, a tela relê a pasta sozinha; com o editor sujo, o Salvar pergunta Sobrescrever, Recarregar ou Cancelar. Suíte e Importar gravam na pasta da suíte aberta. **Virar teste** copia uma suíte inteira (`nome:` e `casos:`).

## Erros, saídas e Ctrl+C

- Código de saída: **0** tudo passou; **1** algum caso, preparo ou limpeza falhou; **2** erro de suíte ou de comando (YAML inválido, arquivo vazio, suíte sem casos, caminho JSON com erro de sintaxe, método ou `type` de esquema inválido, subcomando desconhecido); **130** interrompido com Ctrl+C.
- O erro de suíte aponta a linha do arquivo quando dá.
- `[antes]` e `[depois]` não entram em "N de M casos passaram"; se falharem, o resumo diz e a execução reprova.
- No JUnit, falha de rede ou prazo estourado é `<error>`; asserção que não bate é `<failure>`.
- Ctrl+C (e o **Cancelar** da tela): a 1ª vez desiste do pedido em andamento, não começa caso novo e roda a limpeza (`depois`); a 2ª sai na hora.
- `aura_fetch segredo --apagar NOME` tira o segredo do chaveiro (1 se ele não existia).
- Suíte sem `ambientes:` ignora o ambiente escolhido (na tela e com `-a`). Se nenhuma suíte tem ambientes, `-a` é ignorado com um aviso; se algumas têm e nenhuma tem o nome pedido, é erro (2).
- Segredos (`chaveiro:`, `env:`, variáveis e extrações com token, senha, key, secret, cookie… no nome) aparecem como ••• em toda saída: terminal, JUnit, HTML, histórico e tela, inclusive no esperado, no obtido e nos diffs, e também codificados (URL, JSON com `\u` ou escapado duas vezes, HTML, base64 e o `usuario:senha` do Basic). O header Authorization sai sempre como `Esquema •••`, e campos JSON ou de formulário com nome de segredo saem como •••. Um segredo com menos de 3 caracteres não é procurado no texto livre (o relatório avisa).
- `igual: null` confere que o campo é null. Um caminho sem `$` (`caminho: id`) vale como `$.id`.

## QA automatizado (build com a feature `qa`)

Com `AURAFETCH_QA_TOKEN`, o MCP de QA expõe, além das ferramentas de tela, `qa_captura` (grava um PNG da janela ou de um componente num caminho absoluto) e `qa_avisos` (os últimos avisos/toasts, com título, texto e tipo) e `qa_foco` (o controle com o foco do teclado: caminho, classe, texto, se está à vista e onde).
