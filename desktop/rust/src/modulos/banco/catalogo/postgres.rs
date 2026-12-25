//! As consultas do PostgreSQL, pelo catálogo (`pg_class`, `pg_attribute`, `pg_constraint`):
//! tipos como o `\d` mostra (`varchar(80)`), comentários e FKs de vários campos.

use super::Consultas;

// #region Consultas
/// Fora: os schemas do sistema e as partições (a tabela-mãe representa todas).
pub const CONSULTAS: Consultas = Consultas {
    tabelas: "SELECT n.nspname::text AS esquema, c.relname::text AS nome, \
              CASE WHEN c.relkind IN ('v', 'm') THEN 'VIEW' ELSE 'BASE TABLE' END AS tipo, \
              COALESCE(obj_description(c.oid, 'pg_class'), '') AS comentario \
              FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
              WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f') AND NOT c.relispartition \
              AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
              AND n.nspname NOT LIKE 'pg_toast%' AND n.nspname NOT LIKE 'pg_temp%'",
    colunas: "SELECT n.nspname::text AS esquema, c.relname::text AS tabela, a.attname::text AS nome, \
              format_type(a.atttypid, a.atttypmod) AS tipo, \
              CASE WHEN a.attnotnull THEN 'NO' ELSE 'YES' END AS nulo, \
              COALESCE(pg_get_expr(d.adbin, d.adrelid), '') AS padrao, \
              COALESCE(col_description(c.oid, a.attnum), '') AS comentario, a.attnum::bigint AS ordem \
              FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid \
              JOIN pg_namespace n ON n.oid = c.relnamespace \
              LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum \
              WHERE a.attnum > 0 AND NOT a.attisdropped AND c.relkind IN ('r', 'p', 'v', 'm', 'f') \
              AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
              AND n.nspname NOT LIKE 'pg_toast%' AND n.nspname NOT LIKE 'pg_temp%'",
    chaves: "SELECT n.nspname::text AS esquema, c.relname::text AS tabela, a.attname::text AS coluna, \
             CASE con.contype WHEN 'p' THEN 'PRIMARY KEY' ELSE 'UNIQUE' END AS tipo, con.conname::text AS restricao \
             FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid \
             JOIN pg_namespace n ON n.oid = c.relnamespace \
             CROSS JOIN LATERAL unnest(con.conkey) AS k(attnum) \
             JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum = k.attnum \
             WHERE con.contype IN ('p', 'u') AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
    fks: "SELECT con.conname::text AS nome, n.nspname::text AS esquema, c.relname::text AS tabela, \
          a.attname::text AS coluna, rn.nspname::text AS ref_esquema, rc.relname::text AS ref_tabela, \
          ra.attname::text AS ref_coluna, k.ord::bigint AS posicao \
          FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid \
          JOIN pg_namespace n ON n.oid = c.relnamespace \
          JOIN pg_class rc ON rc.oid = con.confrelid JOIN pg_namespace rn ON rn.oid = rc.relnamespace \
          CROSS JOIN LATERAL unnest(con.conkey, con.confkey) WITH ORDINALITY AS k(attnum, refnum, ord) \
          JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum = k.attnum \
          JOIN pg_attribute ra ON ra.attrelid = rc.oid AND ra.attnum = k.refnum \
          WHERE con.contype = 'f' AND NOT c.relispartition \
          AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
};
// #endregion
