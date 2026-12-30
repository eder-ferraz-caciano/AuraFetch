# Dependências novas: análise de supply chain (scripts JS, formulário de variáveis, proxy)

Data: 29/12/2026. Branch `claude/sad-lumiere-719107`. Tudo foi resolvido **offline**, a partir do cache local do cargo (`cargo --offline`): nada foi baixado.

## O que entrou

| Pacote | Versão | Para quê | Licença | Mantenedor / origem |
|---|---|---|---|---|
| `boa_engine` | 0.22 | Motor de JavaScript dos scripts (pré e pós) | MIT OU Unlicense | Projeto Boa (github.com/boa-dev/boa) |
| `libc` | 0.2 | `setrlimit` no processo filho do script (memória, CPU, arquivo, core) | MIT OU Apache-2.0 | rust-lang/libc |
| `aylis-dbcontrols` (feature `dbcontrols` do `aylis`) | 0.26.0 | DataGrid do formulário de variáveis | a do Aylis | mesmo fornecedor do framework já usado |
| `ureq` / `ureq-proto` | 3.6.0 → 3.6.1 / 0.7.2 → 0.7.3 | Correção do proxy HTTP (URL `http://` vai em forma absoluta, sem CONNECT) | MIT OU Apache-2.0 | algesten/ureq (já era dependência) |

## Como foi checado

- **Lockfile:** o `boa_engine` puxou 53 pacotes. 52 deles batem por nome, versão e checksum com o `Cargo.lock` revisado antes do commit `08789d4`, quando o app antigo usava o mesmo motor. A exceção é `pastey` 0.2.3 → 0.2.4 (MIT/Apache-2.0, as1100k/pastey), uma troca de patch.
- **Typosquat:** os nomes conferem com os pacotes oficiais (`boa_engine`, `libc`, `ureq`, `pastey`), que estão no ecossistema há anos. Nenhum nome parecido ou de autor desconhecido apareceu na árvore nova.
- **`build.rs`:** li os scripts de build dos pacotes novos que têm um: `cpufeatures`, `float16`, `icu_calendar_data` e `icu_locale_fallback_data`. Eles só detectam o alvo e geram constantes. Nenhum acessa a rede, roda processo externo ou lê arquivo fora do próprio pacote.
- **`aylis-dbcontrols`:** já estava no cache, vem do mesmo fornecedor do `aylis` e só acrescentou uma linha ao lock.
- **Recusados, por exigirem download:** `aylis-docview` (prévia de PDF) e a feature `webview` do Aylis (precisa das bibliotecas de desenvolvimento do WebKitGTK). Ficam para quando houver o ok para baixar.

## Isolamento dos scripts (por que o motor é seguro de rodar)

- O script roda em **outro processo**: o próprio AuraFetch, aberto com `AURAFETCH_SCRIPT=1` e `env_clear()`, então não herda variáveis de ambiente nem segredos.
- Limites do sistema: 512 MB de dados, 10 s de CPU, `RLIMIT_FSIZE=0` (não cria arquivo) e sem core dump. O pai mata o filho depois de 30 s.
- O motor não tem `require`, `process`, `fs`, socket, `fetch` nem `XMLHttpRequest`.
- O `pm.sendRequest` **não abre conexão no filho**: o pedido vai ao pai por uma linha de stdout, e o pai envia pelo caminho normal do app. Valem o prazo, o proxy, o TLS e os cookies da requisição, e os segredos são mascarados.
  - Limite de 5 chamadas por script, dentro do prazo total.
  - Só `http://` e `https://`.
  - Em ambiente de produção, POST, PUT, PATCH e DELETE pedem confirmação.
  - Cada chamada aparece no console e no histórico como "(via script)".
- Os scripts vêm **desligados** em cada workspace, e o botão "Ligar scripts no workspace" é explícito.
