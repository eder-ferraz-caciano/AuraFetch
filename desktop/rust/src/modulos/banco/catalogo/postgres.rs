//! As consultas do PostgreSQL, pelo catálogo (`pg_class`, `pg_attribute`, `pg_constraint`):
//! tipos como o `\d` mostra (`varchar(80)`), comentários e FKs de vários campos.

use super::Consultas;

// #region Consultas
/// Fora: os schemas do sistema e as partições (a tabela-mãe representa todas).
pub const CONSULTAS: Consultas = Consultas {
    tabelas: "SELECT n.nspname::text AS esquema, c.relname::text AS nome, \
              CASE WHEN c.relkind IN ('v', 'm') THEN 'VIEW' ELSE 'BASE TABLE' END AS tipo, \
              COALESCE(obj_description(c.oid, 'pg_class'), '') AS comentario, \
              CASE WHEN c.relpersistence = 'u' THEN 'YES' ELSE 'NO' END AS unlogged, \
              CASE WHEN c.relkind = 'p' THEN COALESCE(pg_get_partkeydef(c.oid), '') ELSE '' END AS particao, \
              COALESCE((SELECT pn.nspname || '.' || pc.relname FROM pg_inherits h JOIN pg_class pc ON pc.oid = h.inhparent \
              JOIN pg_namespace pn ON pn.oid = pc.relnamespace WHERE h.inhrelid = c.oid AND c.relispartition LIMIT 1), '') AS particao_de, \
              CASE WHEN c.relispartition THEN COALESCE(pg_get_expr(c.relpartbound, c.oid), '') ELSE '' END AS limites \
              FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
              WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f') \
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
              CASE WHEN s.seqrelid IS NOT NULL AND NOT has_sequence_privilege(s.seqrelid, 'SELECT') THEN 'NO' ELSE 'YES' END AS seq_leitura, \
              COALESCE(col_description(c.oid, a.attnum), '') AS comentario, a.attnum::bigint AS ordem \
              FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid \
              JOIN pg_namespace n ON n.oid = c.relnamespace \
              LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum \
              LEFT JOIN pg_depend dep ON a.attidentity <> '' AND dep.refclassid = 'pg_class'::regclass \
              AND dep.refobjid = c.oid AND dep.refobjsubid = a.attnum AND dep.deptype = 'i' AND dep.classid = 'pg_class'::regclass \
              LEFT JOIN pg_depend dd ON a.attidentity = '' AND dd.classid = 'pg_attrdef'::regclass AND dd.objid = d.oid \
              AND dd.refclassid = 'pg_class'::regclass AND dd.deptype = 'n' \
              AND EXISTS (SELECT 1 FROM pg_class q WHERE q.oid = dd.refobjid AND q.relkind = 'S') \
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
          CASE con.confupdtype WHEN 'c' THEN 'CASCADE' WHEN 'n' THEN 'SET NULL' WHEN 'd' THEN 'SET DEFAULT' WHEN 'r' THEN 'RESTRICT' ELSE '' END AS ao_atualizar, \
          pg_get_constraintdef(con.oid) AS definicao \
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
         WHERE t.typtype = 'd' AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT n.nspname::text, t.typname::text, 'composto', \
         COALESCE((SELECT string_agg(quote_ident(a.attname) || ' ' || format_type(a.atttypid, a.atttypmod), E'\\n' ORDER BY a.attnum) \
         FROM pg_attribute a WHERE a.attrelid = t.typrelid AND a.attnum > 0 AND NOT a.attisdropped), ''), '', '', 'NO' \
         FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace JOIN pg_class r ON r.oid = t.typrelid \
         WHERE t.typtype = 'c' AND r.relkind = 'c' AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
    ),
    regras: Some(
        "SELECT n.nspname::text AS esquema, c.relname::text AS tabela, con.conname::text AS nome, \
         pg_get_constraintdef(con.oid) AS definicao, con.contype::text AS tipo, \
         CASE WHEN con.convalidated THEN 'NO' ELSE 'YES' END AS nao_validada \
         FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE con.contype IN ('c', 'x') AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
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
    // Tudo o que existe nos schemas do usuário (menos o que é de extensão), para conferir com o
    // que o diagrama guardou: o que ele não representa vira aviso
    inventario: &[
        "SELECT CASE c.relkind WHEN 'r' THEN 'tabela' WHEN 'p' THEN 'tabela' WHEN 'v' THEN 'view' \
         WHEN 'm' THEN 'view materializada' WHEN 'f' THEN 'tabela externa' WHEN 'S' THEN 'sequência' \
         WHEN 'c' THEN 'tipo composto' ELSE 'índice' END AS tipo, n.nspname::text AS esquema, c.relname::text AS nome, \
         COALESCE(tc.relname::text, oc.relname::text, '') AS tabela, \
         CASE WHEN c.relpersistence = 'u' THEN 'unlogged' WHEN c.relkind = 'p' THEN 'particionada' \
         WHEN c.relispartition THEN 'partição' ELSE '' END AS detalhe \
         FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         LEFT JOIN pg_index ix ON ix.indexrelid = c.oid LEFT JOIN pg_class tc ON tc.oid = ix.indrelid \
         LEFT JOIN pg_depend od ON c.relkind = 'S' AND od.classid = 'pg_class'::regclass AND od.objid = c.oid \
         AND od.deptype IN ('a', 'i') AND od.refclassid = 'pg_class'::regclass \
         LEFT JOIN pg_class oc ON oc.oid = od.refobjid \
         WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f', 'S', 'c', 'i', 'I') \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname NOT LIKE 'pg_toast%' AND n.nspname NOT LIKE 'pg_temp%' \
         AND NOT EXISTS (SELECT 1 FROM pg_depend e WHERE e.classid = 'pg_class'::regclass AND e.objid = c.oid AND e.deptype = 'e') \
         AND NOT EXISTS (SELECT 1 FROM pg_constraint k WHERE k.conindid = c.oid AND k.contype IN ('p', 'u', 'x')) \
         AND NOT (c.relkind IN ('i', 'I') AND tc.relispartition) \
         UNION ALL \
         SELECT 'restrição ' || con.contype::text, n.nspname::text, con.conname::text, COALESCE(c.relname::text, ''), \
         CASE WHEN con.convalidated THEN '' ELSE 'not valid' END \
         FROM pg_constraint con JOIN pg_namespace n ON n.oid = con.connamespace LEFT JOIN pg_class c ON c.oid = con.conrelid \
         WHERE con.conrelid <> 0 AND NOT c.relispartition AND con.conparentid = 0 \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname NOT LIKE 'pg_toast%' \
         UNION ALL \
         SELECT CASE t.typtype WHEN 'e' THEN 'enum' WHEN 'd' THEN 'domínio' WHEN 'r' THEN 'tipo range' WHEN 'm' THEN 'tipo multirange' ELSE 'tipo base' END, \
         n.nspname::text, t.typname::text, '', '' \
         FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace \
         WHERE t.typtype IN ('e', 'd', 'r', 'm', 'b') AND NOT EXISTS (SELECT 1 FROM pg_type e WHERE e.typarray = t.oid) \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname NOT LIKE 'pg_toast%' \
         AND NOT EXISTS (SELECT 1 FROM pg_depend e WHERE e.classid = 'pg_type'::regclass AND e.objid = t.oid AND e.deptype IN ('e', 'i')) \
         UNION ALL \
         SELECT CASE p.prokind WHEN 'p' THEN 'procedimento' WHEN 'a' THEN 'agregação' ELSE 'função' END, n.nspname::text, p.proname::text, '', '' \
         FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') \
         AND NOT EXISTS (SELECT 1 FROM pg_depend e WHERE e.classid = 'pg_proc'::regclass AND e.objid = p.oid AND e.deptype = 'e') \
         UNION ALL \
         SELECT 'gatilho', n.nspname::text, g.tgname::text, c.relname::text, '' \
         FROM pg_trigger g JOIN pg_class c ON c.oid = g.tgrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE NOT g.tgisinternal AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'regra de reescrita', n.nspname::text, r.rulename::text, c.relname::text, '' \
         FROM pg_rewrite r JOIN pg_class c ON c.oid = r.ev_class JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE r.rulename <> '_RETURN' AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'política', n.nspname::text, p.polname::text, c.relname::text, '' \
         FROM pg_policy p JOIN pg_class c ON c.oid = p.polrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         UNION ALL \
         SELECT 'estatística', n.nspname::text, s.stxname::text, c.relname::text, '' \
         FROM pg_statistic_ext s JOIN pg_class c ON c.oid = s.stxrelid JOIN pg_namespace n ON n.oid = s.stxnamespace \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'extensão', '', e.extname::text, '', '' FROM pg_extension e WHERE e.extname <> 'plpgsql'",
    ],
};
// #endregion
