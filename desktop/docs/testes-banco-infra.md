# Infraestrutura dos testes do banco

Os testes de banco do desktop (`tests/banco*.rs`, sobretudo `banco_matriz` e o gerador) criam e
apagam centenas de bancos. Num servidor com dados em disco isso gerou centenas de GB de escrita
em poucos dias. Por isso eles rodam **só** em containers descartáveis, com os dados em memória.

## Regras

- Nunca aponte os testes para um banco de outro projeto (por exemplo o PG de dev do
  manejo-animais na 5442). Os testes criam e apagam bancos e papéis `aurafetch_mz_*`.
- Os containers escutam só em `127.0.0.1`, em porta sorteada.
- As senhas são aleatórias, ficam num arquivo `chmod 600` fora do `/tmp` (por exemplo
  `~/.cache/aylis/qa17/seg/`) e nunca são impressas. No fim, o arquivo é destruído com `shred -u`.
- A carga usada nos testes "sob carga" é só CPU (um loop em plpgsql e `BENCHMARK` no MySQL).
  Uma consulta com `generate_series` grande gera arquivo temporário e vai ao disco: não use.
- A saída dos testes longos vai para fora do `/tmp` (`~/.cache/...`), que tem cota.

## Postgres

```bash
docker run -d --pull=never --name aurafetch-pg-teste --env-file <arquivo com POSTGRES_PASSWORD> \
  --tmpfs /var/lib/postgresql/data:rw,size=3g -p 127.0.0.1::5432 postgres:17 \
  -c fsync=off -c synchronous_commit=off -c full_page_writes=off \
  -c wal_level=minimal -c max_wal_senders=0
```

## MySQL 8.4

No 8.4 o binlog vem ligado e responde por boa parte da escrita: desligue-o.

```bash
docker run -d --pull=never --name aurafetch-mysql-r22 --env-file <arquivo com MYSQL_ROOT_PASSWORD> \
  --tmpfs /var/lib/mysql:rw,size=3g -p 127.0.0.1::3306 mysql:8 \
  --skip-log-bin --innodb-flush-log-at-trx-commit=0 --innodb-doublewrite=OFF --sync-binlog=0
```

## Variáveis dos testes

| Variável | Valor |
|---|---|
| `AURAFETCH_PG_TESTE`, `AURAFETCH_PG_ADMIN` | `postgres://postgres:<senha>@127.0.0.1:<porta>/postgres` |
| `AURAFETCH_MYSQL_ADMIN` | `mysql://root:<senha>@127.0.0.1:<porta>/mysql` |
| `AURAFETCH_PG_EXEC` | `docker exec aurafetch-pg-teste` (o pg_dump do oráculo) |
| `AURAFETCH_MYSQL_EXEC` | `docker exec aurafetch-mysql-r22` (o mysqldump do oráculo) |
| `CARGO_TARGET_DIR` | fora do `/tmp`, por exemplo `~/.cache/aylis/target-banco` |

Mascare a senha na saída (`sed`) antes de gravar qualquer log.

## No fim

```bash
docker rm -f aurafetch-pg-teste aurafetch-mysql-r22
shred -u <arquivos de senha>
```

Medido em 30/12/2026, em 3 suítes completas sob carga: o PG descartável escreveu 78 MB e o
MySQL 491 MB, contra 305 GB e 158 GB nos dois dias anteriores (PG do manejo e o MySQL com
binlog). O resto da escrita do MySQL é provavelmente o `/tmp` dele (tabelas temporárias); um
`--tmpfs /tmp:size=1g` a mais deve zerá-la.

O banco `manejo` do container descartável é uma cópia só do schema (`pg_dump -s` do PG do
manejo, que é só leitura), para os testes que leem um schema real (`banco.rs`,
`banco_catalogo.rs`).

Para medir a escrita, use `docker stats --no-stream --format '{{.Name}} {{.BlockIO}}'` antes e
depois. Com os dados em tmpfs, a escrita em disco dos dois containers deve ficar perto de zero.
