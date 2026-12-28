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
              CASE WHEN s.seqcycle THEN 'YES' ELSE 'NO' END AS seq_ciclo, \
              CASE WHEN s.seqmin = CASE WHEN s.seqincrement > 0 THEN 1 WHEN s.seqtypid = 'int2'::regtype THEN -32768 \
              WHEN s.seqtypid = 'int4'::regtype THEN -2147483648 ELSE -9223372036854775808 END THEN '' ELSE COALESCE(s.seqmin::text, '') END AS seq_min, \
              CASE WHEN s.seqmax = CASE WHEN s.seqincrement < 0 THEN -1 WHEN s.seqtypid = 'int2'::regtype THEN 32767 \
              WHEN s.seqtypid = 'int4'::regtype THEN 2147483647 ELSE 9223372036854775807 END THEN '' ELSE COALESCE(s.seqmax::text, '') END AS seq_max, \
              CASE WHEN s.seqcache = 1 THEN '' ELSE COALESCE(s.seqcache::text, '') END AS seq_cache, \
              COALESCE(CASE WHEN sp.pode THEN pg_sequence_last_value(s.seqrelid)::text END, '') AS seq_atual, \
              CASE WHEN sp.pode IS FALSE THEN 'NO' ELSE 'YES' END AS seq_leitura, \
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
              LEFT JOIN LATERAL (SELECT has_sequence_privilege(s.seqrelid, 'SELECT') AS pode) sp ON s.seqrelid IS NOT NULL \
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
         json_agg(e.enumlabel ORDER BY e.enumsortorder)::text AS valores, '' AS base, '' AS regra, 'NO' AS nao_nulo \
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
         COALESCE((SELECT json_agg(quote_ident(a.attname) || ' ' || format_type(a.atttypid, a.atttypmod) ORDER BY a.attnum)::text \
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
         COALESCE((SELECT json_agg(a.attname ORDER BY k.ord)::text FROM unnest(ix.indkey) WITH ORDINALITY AS k(attnum, ord) \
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
         SELECT 'política', n.nspname::text, p.polname::text, c.relname::text, \
         CASE WHEN p.polpermissive THEN 'PERMISSIVE' ELSE 'RESTRICTIVE' END || chr(31) || \
         CASE p.polcmd WHEN 'r' THEN 'SELECT' WHEN 'a' THEN 'INSERT' WHEN 'w' THEN 'UPDATE' WHEN 'd' THEN 'DELETE' ELSE 'ALL' END || chr(31) || \
         array_to_string(ARRAY(SELECT CASE WHEN r = 0 THEN 'PUBLIC' ELSE pg_get_userbyid(r) END FROM unnest(p.polroles) AS r), chr(30)) || chr(31) || \
         COALESCE(pg_get_expr(p.polqual, p.polrelid), '') || chr(31) || COALESCE(pg_get_expr(p.polwithcheck, p.polrelid), '') \
         FROM pg_policy p JOIN pg_class c ON c.oid = p.polrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         UNION ALL \
         SELECT 'estatística', n.nspname::text, s.stxname::text, c.relname::text, '' \
         FROM pg_statistic_ext s JOIN pg_class c ON c.oid = s.stxrelid JOIN pg_namespace n ON n.oid = s.stxnamespace \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'extensão', en.nspname::text, e.extname::text, '', '' FROM pg_extension e \
         JOIN pg_namespace en ON en.oid = e.extnamespace WHERE e.extname <> 'plpgsql' \
         UNION ALL \
         SELECT 'schema', n.nspname::text, n.nspname::text, '', '' FROM pg_namespace n \
         WHERE n.nspname NOT LIKE 'pg\\_%' AND n.nspname NOT IN ('information_schema', 'public') \
         AND NOT EXISTS (SELECT 1 FROM pg_depend d WHERE d.classid = 'pg_namespace'::regclass AND d.objid = n.oid AND d.deptype = 'e')",
        // O que o diagrama guarda e não vem das consultas principais (o montar aplica): segurança
        // por linha, herança, STORAGE, privilégios e comentários de índice e de restrição
        "SELECT 'segurança por linha' AS tipo, n.nspname::text AS esquema, c.relname::text AS nome, c.relname::text AS tabela, \
         CASE WHEN c.relrowsecurity THEN 'ligada' ELSE '' END || CASE WHEN c.relforcerowsecurity THEN ' forçada' ELSE '' END AS detalhe \
         FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE (c.relrowsecurity OR c.relforcerowsecurity) AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'herança', n.nspname::text, pn.nspname || '.' || pc.relname, c.relname::text, h.inhseqno::text \
         FROM pg_inherits h JOIN pg_class c ON c.oid = h.inhrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         JOIN pg_class pc ON pc.oid = h.inhparent JOIN pg_namespace pn ON pn.oid = pc.relnamespace \
         WHERE NOT c.relispartition AND c.relkind IN ('r', 'p') AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'campo herdado', n.nspname::text, a.attname::text, c.relname::text, '' \
         FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE a.attnum > 0 AND NOT a.attisdropped AND NOT a.attislocal AND NOT c.relispartition AND c.relkind IN ('r', 'p') \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'restrição herdada', n.nspname::text, con.conname::text, c.relname::text, '' \
         FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE NOT con.conislocal AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'armazenamento', n.nspname::text, a.attname::text, c.relname::text, \
         CASE a.attstorage WHEN 'p' THEN 'PLAIN' WHEN 'e' THEN 'EXTERNAL' WHEN 'm' THEN 'MAIN' ELSE 'EXTENDED' END \
         FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         JOIN pg_type ty ON ty.oid = a.atttypid \
         WHERE a.attnum > 0 AND NOT a.attisdropped AND a.attstorage <> ty.typstorage AND c.relkind IN ('r', 'p') \
         AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT CASE WHEN c.relkind IN ('r', 'p') THEN 'privilégio' WHEN c.relkind = 'S' THEN 'privilégio de sequência' ELSE 'privilégio de view' END, \
         n.nspname::text, x.privilege_type::text, c.relname::text, \
         CASE WHEN x.grantee = 0 THEN 'PUBLIC' ELSE pg_get_userbyid(x.grantee) END || chr(31) || CASE WHEN x.is_grantable THEN 'YES' ELSE 'NO' END \
         FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace CROSS JOIN LATERAL aclexplode(c.relacl) AS x \
         WHERE c.relacl IS NOT NULL AND c.relkind IN ('r', 'p', 'v', 'm', 'S', 'f') AND x.grantee <> c.relowner \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'privilégio de campo', n.nspname::text, a.attname::text, c.relname::text, \
         CASE WHEN x.grantee = 0 THEN 'PUBLIC' ELSE pg_get_userbyid(x.grantee) END || chr(31) || x.privilege_type || chr(31) || \
         CASE WHEN x.is_grantable THEN 'YES' ELSE 'NO' END \
         FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         CROSS JOIN LATERAL aclexplode(a.attacl) AS x \
         WHERE a.attacl IS NOT NULL AND a.attnum > 0 AND NOT a.attisdropped AND x.grantee <> c.relowner \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'comentário de índice', n.nspname::text, i.relname::text, c.relname::text, ds.description \
         FROM pg_index ix JOIN pg_class i ON i.oid = ix.indexrelid JOIN pg_class c ON c.oid = ix.indrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         JOIN pg_description ds ON ds.objoid = i.oid AND ds.classoid = 'pg_class'::regclass AND ds.objsubid = 0 \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'comentário de restrição', n.nspname::text, con.conname::text, COALESCE(c.relname::text, ''), ds.description \
         FROM pg_constraint con JOIN pg_namespace n ON n.oid = con.connamespace LEFT JOIN pg_class c ON c.oid = con.conrelid \
         JOIN pg_description ds ON ds.objoid = con.oid AND ds.classoid = 'pg_constraint'::regclass \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema')",
        // PG 14+: o COMPRESSION do campo (num servidor antigo a parte falha sozinha, com aviso)
        "SELECT 'compressão' AS tipo, n.nspname::text AS esquema, a.attname::text AS nome, c.relname::text AS tabela, \
         CASE a.attcompression WHEN 'p' THEN 'pglz' WHEN 'l' THEN 'lz4' END AS detalhe \
         FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE a.attnum > 0 AND NOT a.attisdropped AND a.attcompression IN ('p', 'l') AND c.relkind IN ('r', 'p') \
         AND NOT c.relispartition AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
        // O que o diagrama não guarda (cada tipo vira aviso pelo nome do catálogo)
        "SELECT 'gatilho de evento' AS tipo, '' AS esquema, e.evtname::text AS nome, '' AS tabela, '' AS detalhe \
         FROM pg_event_trigger e \
         WHERE NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_event_trigger'::regclass AND x.objid = e.oid AND x.deptype = 'e') \
         UNION ALL SELECT 'publicação', '', p.pubname::text, '', '' FROM pg_publication p \
         UNION ALL \
         SELECT CASE k.relname WHEN 'pg_operator' THEN 'operador' WHEN 'pg_opclass' THEN 'classe de operador' \
         WHEN 'pg_opfamily' THEN 'família de operador' WHEN 'pg_conversion' THEN 'conversão' WHEN 'pg_collation' THEN 'collation' \
         WHEN 'pg_ts_config' THEN 'configuração de busca textual' WHEN 'pg_ts_dict' THEN 'dicionário de busca textual' \
         WHEN 'pg_ts_parser' THEN 'analisador de busca textual' ELSE 'modelo de busca textual' END, o.esquema, o.nome, '', '' \
         FROM ( \
           SELECT 'pg_operator'::regclass AS classe, x.oid, x.oprnamespace AS ns, x.oprname::text AS nome FROM pg_operator x \
           UNION ALL SELECT 'pg_opclass'::regclass, x.oid, x.opcnamespace, x.opcname::text FROM pg_opclass x \
           UNION ALL SELECT 'pg_opfamily'::regclass, x.oid, x.opfnamespace, x.opfname::text FROM pg_opfamily x \
           UNION ALL SELECT 'pg_conversion'::regclass, x.oid, x.connamespace, x.conname::text FROM pg_conversion x \
           UNION ALL SELECT 'pg_collation'::regclass, x.oid, x.collnamespace, x.collname::text FROM pg_collation x \
           UNION ALL SELECT 'pg_ts_config'::regclass, x.oid, x.cfgnamespace, x.cfgname::text FROM pg_ts_config x \
           UNION ALL SELECT 'pg_ts_dict'::regclass, x.oid, x.dictnamespace, x.dictname::text FROM pg_ts_dict x \
           UNION ALL SELECT 'pg_ts_parser'::regclass, x.oid, x.prsnamespace, x.prsname::text FROM pg_ts_parser x \
           UNION ALL SELECT 'pg_ts_template'::regclass, x.oid, x.tmplnamespace, x.tmplname::text FROM pg_ts_template x \
         ) AS b CROSS JOIN LATERAL (SELECT n.nspname::text AS esquema, b.nome AS nome FROM pg_namespace n WHERE n.oid = b.ns) AS o \
         JOIN pg_class k ON k.oid = b.classe \
         WHERE o.esquema NOT IN ('pg_catalog', 'information_schema') AND o.esquema NOT LIKE 'pg_toast%' \
         AND NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = b.classe AND x.objid = b.oid AND x.deptype IN ('e', 'i', 'a')) \
         UNION ALL \
         SELECT 'cast', '', format_type(c.castsource, NULL) || ' AS ' || format_type(c.casttarget, NULL), '', '' FROM pg_cast c \
         WHERE c.oid >= 16384 AND NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_cast'::regclass AND x.objid = c.oid AND x.deptype = 'e') \
         UNION ALL \
         SELECT 'transform', '', format_type(t.trftype, NULL) || ' ' || l.lanname, '', '' FROM pg_transform t JOIN pg_language l ON l.oid = t.trflang \
         WHERE NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_transform'::regclass AND x.objid = t.oid AND x.deptype = 'e') \
         UNION ALL \
         SELECT 'linguagem', '', l.lanname::text, '', '' FROM pg_language l WHERE l.oid >= 16384 \
         AND NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_language'::regclass AND x.objid = l.oid AND x.deptype = 'e') \
         UNION ALL \
         SELECT 'método de acesso', '', a.amname::text, '', '' FROM pg_am a WHERE a.oid >= 16384 \
         AND NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_am'::regclass AND x.objid = a.oid AND x.deptype = 'e') \
         UNION ALL \
         SELECT 'foreign data wrapper', '', w.fdwname::text, '', '' FROM pg_foreign_data_wrapper w \
         WHERE NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_foreign_data_wrapper'::regclass AND x.objid = w.oid AND x.deptype = 'e') \
         UNION ALL SELECT 'servidor externo', '', s.srvname::text, '', '' FROM pg_foreign_server s \
         UNION ALL \
         SELECT 'privilégio padrão (ALTER DEFAULT PRIVILEGES)', COALESCE(n.nspname::text, ''), \
         pg_get_userbyid(a.defaclrole) || ' ' || CASE a.defaclobjtype WHEN 'r' THEN 'tabelas' WHEN 'S' THEN 'sequências' \
         WHEN 'f' THEN 'funções' WHEN 'T' THEN 'tipos' ELSE 'schemas' END, '', '' \
         FROM pg_default_acl a LEFT JOIN pg_namespace n ON n.oid = a.defaclnamespace \
         UNION ALL \
         SELECT 'privilégio de schema', '', n.nspname::text, '', '' FROM pg_namespace n \
         WHERE n.nspacl IS NOT NULL AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname NOT LIKE 'pg_%' \
         AND n.nspacl IS DISTINCT FROM (SELECT i.initprivs FROM pg_init_privs i WHERE i.objoid = n.oid AND i.classoid = 'pg_namespace'::regclass) \
         AND n.nspacl IS DISTINCT FROM acldefault('n', n.nspowner) \
         UNION ALL \
         SELECT 'privilégio de tipo', n.nspname::text, t.typname::text, '', '' FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace \
         WHERE t.typacl IS NOT NULL AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'privilégio de função', n.nspname::text, p.proname::text, '', '' FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace \
         WHERE p.proacl IS NOT NULL AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         AND NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = 'pg_proc'::regclass AND x.objid = p.oid AND x.deptype = 'e') \
         UNION ALL \
         SELECT 'comentário', '', pg_describe_object(ds.classoid, ds.objoid, ds.objsubid), '', '' FROM pg_description ds \
         WHERE ds.objoid >= 16384 AND ds.classoid NOT IN ('pg_constraint'::regclass, 'pg_extension'::regclass) \
         AND NOT (ds.classoid = 'pg_class'::regclass AND EXISTS (SELECT 1 FROM pg_class c WHERE c.oid = ds.objoid AND c.relkind IN ('r', 'p', 'i', 'I'))) \
         AND NOT EXISTS (SELECT 1 FROM pg_depend x WHERE x.classid = ds.classoid AND x.objid = ds.objoid AND x.deptype = 'e') \
         AND NOT (ds.classoid = 'pg_namespace'::regclass AND ds.objoid IN (SELECT oid FROM pg_namespace WHERE nspname LIKE 'pg_%' OR nspname = 'information_schema')) \
         UNION ALL \
         SELECT 'comentário de extensão alterado', '', e.extname::text, '', '' FROM pg_extension e \
         JOIN pg_description ds ON ds.objoid = e.oid AND ds.classoid = 'pg_extension'::regclass \
         LEFT JOIN pg_available_extensions av ON av.name = e.extname WHERE ds.description IS DISTINCT FROM av.comment \
         UNION ALL \
         SELECT 'identidade de réplica (REPLICA IDENTITY)', n.nspname::text, c.relname::text, '', '' FROM pg_class c \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE c.relkind IN ('r', 'p') AND c.relreplident <> 'd' AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'CLUSTER ON', n.nspname::text, i.relname::text, c.relname::text, '' FROM pg_index ix \
         JOIN pg_class i ON i.oid = ix.indexrelid JOIN pg_class c ON c.oid = ix.indrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE ix.indisclustered AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'opções de tabela (WITH)', n.nspname::text, c.relname::text, '', array_to_string(c.reloptions, ', ') FROM pg_class c \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE c.reloptions IS NOT NULL AND c.relkind IN ('r', 'p') AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'opções de campo (SET (...))', n.nspname::text, a.attname::text, c.relname::text, '' FROM pg_attribute a \
         JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE EXISTS (SELECT 1 FROM unnest(a.attoptions) o WHERE split_part(o, '=', 1) IN ('n_distinct', 'n_distinct_inherited')) AND a.attnum > 0 AND c.relkind IN ('r', 'p') AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'alvo de estatística do campo (SET STATISTICS)', n.nspname::text, a.attname::text, c.relname::text, '' FROM pg_attribute a \
         JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE COALESCE(a.attstattarget, -1) >= 0 AND a.attnum > 0 AND c.relkind IN ('r', 'p') \
         AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         UNION ALL \
         SELECT 'tablespace', n.nspname::text, c.relname::text, '', '' FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE c.reltablespace <> 0 AND c.relkind IN ('r', 'p', 'i', 'm') AND n.nspname NOT LIKE 'pg\\_%' \
         AND n.nspname <> 'information_schema' \
         UNION ALL \
         SELECT 'gatilho desligado ou só de réplica', n.nspname::text, g.tgname::text, c.relname::text, '' FROM pg_trigger g \
         JOIN pg_class c ON c.oid = g.tgrelid JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE NOT g.tgisinternal AND g.tgenabled <> 'O' AND n.nspname NOT IN ('pg_catalog', 'information_schema')",
        // Partes que dependem de privilégio (cada uma falha sozinha, com aviso)
        "SELECT 'assinatura (SUBSCRIPTION)' AS tipo, '' AS esquema, s.subname::text AS nome, '' AS tabela, '' AS detalhe \
         FROM pg_subscription s WHERE s.subdbid = (SELECT oid FROM pg_database WHERE datname = current_database())",
        "SELECT 'mapeamento de usuário' AS tipo, '' AS esquema, m.srvname || ' ' || m.usename AS nome, '' AS tabela, '' AS detalhe \
         FROM pg_user_mappings m",
        "SELECT 'objeto grande (large object)' AS tipo, '' AS esquema, l.oid::text AS nome, '' AS tabela, '' AS detalhe \
         FROM pg_largeobject_metadata l \
         UNION ALL \
         SELECT 'rótulo de segurança', '', pg_describe_object(s.classoid, s.objoid, s.objsubid), '', s.provider FROM pg_seclabel s",
    ],
};
// #endregion
