//! As consultas do SQLite, pelo `sqlite_master` e pelas funções `pragma_*` (sem schema).

use super::Consultas;

// #region Consultas
pub const CONSULTAS: Consultas = Consultas {
    tabelas: "SELECT '' AS esquema, name AS nome, CASE type WHEN 'view' THEN 'VIEW' ELSE 'BASE TABLE' END AS tipo, \
              '' AS comentario FROM sqlite_master \
              WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%'",
    colunas: "SELECT '' AS esquema, m.name AS tabela, p.name AS nome, p.type AS tipo, \
              CASE WHEN p.\"notnull\" = 1 OR p.pk > 0 THEN 'NO' ELSE 'YES' END AS nulo, \
              COALESCE(p.dflt_value, '') AS padrao, '' AS comentario, p.cid AS ordem \
              FROM sqlite_master m JOIN pragma_table_info(m.name) p \
              WHERE m.type IN ('table', 'view') AND m.name NOT LIKE 'sqlite_%'",
    chaves: "SELECT '' AS esquema, m.name AS tabela, p.name AS coluna, 'PRIMARY KEY' AS tipo, 'pk' AS restricao \
             FROM sqlite_master m JOIN pragma_table_info(m.name) p \
             WHERE m.type = 'table' AND p.pk > 0 AND m.name NOT LIKE 'sqlite_%' \
             UNION ALL \
             SELECT '' AS esquema, m.name AS tabela, ii.name AS coluna, 'UNIQUE' AS tipo, il.name AS restricao \
             FROM sqlite_master m JOIN pragma_index_list(m.name) il JOIN pragma_index_info(il.name) ii \
             WHERE m.type = 'table' AND il.\"unique\" = 1 AND il.origin = 'u'",
    fks: "SELECT 'fk_' || m.name || '_' || f.id AS nome, '' AS esquema, m.name AS tabela, f.\"from\" AS coluna, \
          '' AS ref_esquema, f.\"table\" AS ref_tabela, COALESCE(f.\"to\", '') AS ref_coluna, f.seq AS posicao, \
          f.on_delete AS ao_excluir, f.on_update AS ao_atualizar \
          FROM sqlite_master m JOIN pragma_foreign_key_list(m.name) f WHERE m.type = 'table'",
    tipos: None,
    regras: None,
    indices: None,
    inventario: &[],
};
// #endregion
