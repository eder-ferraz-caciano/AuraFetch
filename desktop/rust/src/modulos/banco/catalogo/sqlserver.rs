//! As consultas do SQL Server, pelo `INFORMATION_SCHEMA` e pelas descrições
//! (`MS_Description`) do `sys.extended_properties`.

use super::Consultas;

// #region Consultas
pub const CONSULTAS: Consultas = Consultas {
    tabelas: "SELECT t.TABLE_SCHEMA AS esquema, t.TABLE_NAME AS nome, t.TABLE_TYPE AS tipo, \
              COALESCE(CAST(ep.value AS nvarchar(4000)), '') AS comentario \
              FROM INFORMATION_SCHEMA.TABLES t \
              LEFT JOIN sys.extended_properties ep ON ep.major_id = OBJECT_ID(QUOTENAME(t.TABLE_SCHEMA) + '.' + QUOTENAME(t.TABLE_NAME)) \
              AND ep.minor_id = 0 AND ep.name = 'MS_Description' \
              WHERE t.TABLE_SCHEMA NOT IN ('sys', 'INFORMATION_SCHEMA')",
    colunas: "SELECT c.TABLE_SCHEMA AS esquema, c.TABLE_NAME AS tabela, c.COLUMN_NAME AS nome, \
              c.DATA_TYPE + CASE WHEN c.CHARACTER_MAXIMUM_LENGTH = -1 THEN '(max)' \
              WHEN c.CHARACTER_MAXIMUM_LENGTH IS NOT NULL THEN '(' + CAST(c.CHARACTER_MAXIMUM_LENGTH AS varchar(12)) + ')' \
              WHEN c.DATA_TYPE IN ('decimal', 'numeric') THEN '(' + CAST(c.NUMERIC_PRECISION AS varchar(4)) + ',' + CAST(c.NUMERIC_SCALE AS varchar(4)) + ')' \
              ELSE '' END AS tipo, \
              c.IS_NULLABLE AS nulo, COALESCE(c.COLUMN_DEFAULT, '') AS padrao, \
              COALESCE(CAST(ep.value AS nvarchar(4000)), '') AS comentario, CAST(c.ORDINAL_POSITION AS bigint) AS ordem \
              FROM INFORMATION_SCHEMA.COLUMNS c \
              LEFT JOIN sys.extended_properties ep ON ep.major_id = OBJECT_ID(QUOTENAME(c.TABLE_SCHEMA) + '.' + QUOTENAME(c.TABLE_NAME)) \
              AND ep.minor_id = COLUMNPROPERTY(ep.major_id, c.COLUMN_NAME, 'ColumnId') AND ep.name = 'MS_Description' \
              WHERE c.TABLE_SCHEMA NOT IN ('sys', 'INFORMATION_SCHEMA')",
    chaves: "SELECT k.TABLE_SCHEMA AS esquema, k.TABLE_NAME AS tabela, k.COLUMN_NAME AS coluna, \
             t.CONSTRAINT_TYPE AS tipo, k.CONSTRAINT_NAME AS restricao \
             FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE k \
             JOIN INFORMATION_SCHEMA.TABLE_CONSTRAINTS t ON t.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA \
             AND t.CONSTRAINT_NAME = k.CONSTRAINT_NAME \
             WHERE t.CONSTRAINT_TYPE IN ('PRIMARY KEY', 'UNIQUE')",
    fks: "SELECT rc.CONSTRAINT_NAME AS nome, k.TABLE_SCHEMA AS esquema, k.TABLE_NAME AS tabela, k.COLUMN_NAME AS coluna, \
          r.TABLE_SCHEMA AS ref_esquema, r.TABLE_NAME AS ref_tabela, r.COLUMN_NAME AS ref_coluna, \
          CAST(k.ORDINAL_POSITION AS bigint) AS posicao \
          FROM INFORMATION_SCHEMA.REFERENTIAL_CONSTRAINTS rc \
          JOIN INFORMATION_SCHEMA.KEY_COLUMN_USAGE k ON k.CONSTRAINT_SCHEMA = rc.CONSTRAINT_SCHEMA \
          AND k.CONSTRAINT_NAME = rc.CONSTRAINT_NAME \
          JOIN INFORMATION_SCHEMA.KEY_COLUMN_USAGE r ON r.CONSTRAINT_SCHEMA = rc.UNIQUE_CONSTRAINT_SCHEMA \
          AND r.CONSTRAINT_NAME = rc.UNIQUE_CONSTRAINT_NAME AND r.ORDINAL_POSITION = k.ORDINAL_POSITION",
    tipos: None,
    regras: None,
    indices: None,
    inventario: &[],
};
// #endregion
