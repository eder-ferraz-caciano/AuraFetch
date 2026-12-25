//! As consultas do MySQL e do MariaDB, pelo `information_schema` do banco conectado.

use super::Consultas;

// #region Consultas
pub const CONSULTAS: Consultas = Consultas {
    tabelas: "SELECT TABLE_SCHEMA AS esquema, TABLE_NAME AS nome, TABLE_TYPE AS tipo, \
              COALESCE(TABLE_COMMENT, '') AS comentario \
              FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE()",
    colunas: "SELECT TABLE_SCHEMA AS esquema, TABLE_NAME AS tabela, COLUMN_NAME AS nome, COLUMN_TYPE AS tipo, \
              IS_NULLABLE AS nulo, \
              CASE WHEN EXTRA LIKE '%GENERATED%' THEN '' ELSE COALESCE(COLUMN_DEFAULT, '') END AS padrao, \
              CASE WHEN EXTRA LIKE '%GENERATED%' THEN COALESCE(GENERATION_EXPRESSION, '') ELSE '' END AS gerada, \
              CASE WHEN EXTRA LIKE '%VIRTUAL GENERATED%' THEN 'YES' ELSE '' END AS gerada_virtual, \
              COALESCE(COLUMN_COMMENT, '') AS comentario, ORDINAL_POSITION AS ordem \
              FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE()",
    chaves: "SELECT k.TABLE_SCHEMA AS esquema, k.TABLE_NAME AS tabela, k.COLUMN_NAME AS coluna, \
             t.CONSTRAINT_TYPE AS tipo, k.CONSTRAINT_NAME AS restricao \
             FROM information_schema.KEY_COLUMN_USAGE k \
             JOIN information_schema.TABLE_CONSTRAINTS t ON t.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA \
             AND t.TABLE_NAME = k.TABLE_NAME AND t.CONSTRAINT_NAME = k.CONSTRAINT_NAME \
             WHERE t.CONSTRAINT_TYPE IN ('PRIMARY KEY', 'UNIQUE') AND k.TABLE_SCHEMA = DATABASE()",
    fks: "SELECT CONSTRAINT_NAME AS nome, TABLE_SCHEMA AS esquema, TABLE_NAME AS tabela, COLUMN_NAME AS coluna, \
          REFERENCED_TABLE_SCHEMA AS ref_esquema, REFERENCED_TABLE_NAME AS ref_tabela, \
          REFERENCED_COLUMN_NAME AS ref_coluna, ORDINAL_POSITION AS posicao \
          FROM information_schema.KEY_COLUMN_USAGE \
          WHERE TABLE_SCHEMA = DATABASE() AND REFERENCED_TABLE_NAME IS NOT NULL",
    tipos: None,
    regras: None,
    indices: None,
};
// #endregion
