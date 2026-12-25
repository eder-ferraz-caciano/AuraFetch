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
              format_type(a.atttypid, a.atttypmod) || CASE WHEN a.attcollation <> 0 AND a.attcollation <> ty.typcollation \
              THEN ' COLLATE ' || quote_ident(co.collname) ELSE '' END AS tipo, \
              CASE WHEN a.attnotnull THEN 'NO' ELSE 'YES' END AS nulo, \
              CASE WHEN a.attgenerated = 's' THEN '' ELSE COALESCE(pg_get_expr(d.adbin, d.adrelid), '') END AS padrao, \
              CASE WHEN a.attgenerated = 's' THEN COALESCE(pg_get_expr(d.adbin, d.adrelid), '') ELSE '' END AS gerada, \
              CASE a.attidentity WHEN 'a' THEN 'ALWAYS' WHEN 'd' THEN 'BY DEFAULT' ELSE '' END AS identidade, \
              COALESCE(s.seqstart::text, '') AS seq_inicio, COALESCE(s.seqincrement::text, '') AS seq_passo, \
              COALESCE(ps.last_value::text, '') AS seq_atual, \
              COALESCE(col_description(c.oid, a.attnum), '') AS comentario, a.attnum::bigint AS ordem \
              FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid \
              JOIN pg_namespace n ON n.oid = c.relnamespace \
              LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum \
              LEFT JOIN pg_depend dep ON a.attidentity <> '' AND dep.refclassid = 'pg_class'::regclass \
              AND dep.refobjid = c.oid AND dep.refobjsubid = a.attnum AND dep.deptype = 'i' AND dep.classid = 'pg_class'::regclass \
              LEFT JOIN pg_depend dd ON a.attidentity = '' AND dd.classid = 'pg_attrdef'::regclass AND dd.objid = d.oid \
              AND dd.refclassid = 'pg_class'::regclass AND dd.deptype = 'n' \
              LEFT JOIN pg_sequence s ON s.seqrelid = COALESCE(dep.objid, dd.refobjid) \
              JOIN pg_type ty ON ty.oid = a.atttypid LEFT JOIN pg_collation co ON co.oid = a.attcollation \
              LEFT JOIN pg_class sc ON sc.oid = s.seqrelid LEFT JOIN pg_namespace sn ON sn.oid = sc.relnamespace \
              LEFT JOIN pg_sequences ps ON ps.schemaname = sn.nspname AND ps.sequencename = sc.relname \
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
          ra.attname::text AS ref_coluna, k.ord::bigint AS posicao, \
          CASE con.confdeltype WHEN 'c' THEN 'CASCADE' WHEN 'n' THEN 'SET NULL' WHEN 'd' THEN 'SET DEFAULT' WHEN 'r' THEN 'RESTRICT' ELSE '' END AS ao_excluir, \
          CASE con.confupdtype WHEN 'c' THEN 'CASCADE' WHEN 'n' THEN 'SET NULL' WHEN 'd' THEN 'SET DEFAULT' WHEN 'r' THEN 'RESTRICT' ELSE '' END AS ao_atualizar \
          FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid \
          JOIN pg_namespace n ON n.oid = c.relnamespace \
          JOIN pg_class rc ON rc.oid = con.confrelid JOIN pg_namespace rn ON rn.oid = rc.relnamespace \
          CROSS JOIN LATERAL unnest(con.conkey, con.confkey) WITH ORDINALITY AS k(attnum, refnum, ord) \
          JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum = k.attnum \
          JOIN pg_attribute ra ON ra.attrelid = rc.oid AND ra.attnum = k.refnum \
          WHERE con.contype = 'f' AND NOT c.relispartition \
          AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
    tipos: Some(
        "SELECT n.nspname::text AS esquema, t.typname::text AS nome, 'enum' AS tipo, \
         string_agg(e.enumlabel, E'\\n' ORDER BY e.enumsortorder) AS valores, '' AS base, '' AS regra, 'NO' AS nao_nulo \
         FROM pg_type t JOIN pg_enum e ON e.enumtypid = t.oid JOIN pg_namespace n ON n.oid = t.typnamespace \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') GROUP BY n.nspname, t.typname \
         UNION ALL \
         SELECT n.nspname::text, t.typname::text, 'dominio', '', format_type(t.typbasetype, t.typtypmod), \
         COALESCE((SELECT string_agg(pg_get_constraintdef(k.oid), ' ' ORDER BY k.conname) FROM pg_constraint k WHERE k.contypid = t.oid AND k.contype = 'c'), ''), \
         CASE WHEN t.typnotnull THEN 'YES' ELSE 'NO' END \
         FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace \
         WHERE t.typtype = 'd' AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
    ),
    regras: Some(
        "SELECT n.nspname::text AS esquema, c.relname::text AS tabela, con.conname::text AS nome, \
         pg_get_constraintdef(con.oid) AS definicao \
         FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE con.contype = 'c' AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
    ),
    indices: Some(
        "SELECT n.nspname::text AS esquema, c.relname::text AS tabela, i.relname::text AS nome, \
         CASE WHEN ix.indisunique THEN 'YES' ELSE 'NO' END AS unico, pg_get_indexdef(ix.indexrelid) AS definicao, \
         COALESCE((SELECT string_agg(a.attname, E'\\n' ORDER BY k.ord) FROM unnest(ix.indkey) WITH ORDINALITY AS k(attnum, ord) \
         JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum = k.attnum WHERE k.attnum > 0), '') AS colunas, \
         CASE WHEN 0 = ANY (ix.indkey::int2[]) OR ix.indpred IS NOT NULL OR ix.indnkeyatts < ix.indnatts OR i.reloptions IS NOT NULL THEN 'YES' ELSE 'NO' END AS expressao \
         FROM pg_index ix JOIN pg_class i ON i.oid = ix.indexrelid JOIN pg_class c ON c.oid = ix.indrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE NOT ix.indisprimary AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         AND n.nspname NOT LIKE 'pg_toast%' \
         AND NOT EXISTS (SELECT 1 FROM pg_constraint k WHERE k.conindid = ix.indexrelid AND k.contype IN ('p', 'u', 'x'))",
    ),
};
// #endregion
