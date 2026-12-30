//! As consultas do MySQL e do MariaDB, pelo `information_schema` do banco conectado.

use super::Consultas;

// #region Consultas
pub const CONSULTAS: Consultas = Consultas {
    tabelas: "SELECT TABLE_SCHEMA AS esquema, TABLE_NAME AS nome, TABLE_TYPE AS tipo, \
              COALESCE(TABLE_COMMENT, '') AS comentario, \
              COALESCE((SELECT CONCAT('PARTITION BY ', MAX(p.PARTITION_METHOD), ' (', MAX(p.PARTITION_EXPRESSION), ')', \
              CASE WHEN MAX(p.PARTITION_METHOD) LIKE '%RANGE%' OR MAX(p.PARTITION_METHOD) LIKE '%LIST%' THEN CONCAT(' (', \
              GROUP_CONCAT(CONCAT('PARTITION `', REPLACE(p.PARTITION_NAME, '`', '``'), '` VALUES ', \
              CASE WHEN p.PARTITION_METHOD LIKE '%RANGE%' THEN CONCAT('LESS THAN (', p.PARTITION_DESCRIPTION, ')') \
              ELSE CONCAT('IN (', p.PARTITION_DESCRIPTION, ')') END) ORDER BY p.PARTITION_ORDINAL_POSITION SEPARATOR ', '), ')') \
              ELSE CONCAT(' PARTITIONS ', COUNT(*)) END) \
              FROM information_schema.PARTITIONS p WHERE p.TABLE_SCHEMA = TABLES.TABLE_SCHEMA AND p.TABLE_NAME = TABLES.TABLE_NAME \
              AND p.PARTITION_NAME IS NOT NULL HAVING COUNT(*) > 0), '') AS particao, \
              CASE WHEN ENGINE IS NULL OR ENGINE = 'InnoDB' THEN '' ELSE ENGINE END AS motor, \
              CASE WHEN TABLE_COLLATION IS NULL OR TABLE_COLLATION = 'utf8mb4_0900_ai_ci' THEN '' \
              ELSE COALESCE((SELECT co.CHARACTER_SET_NAME FROM information_schema.COLLATIONS co \
              WHERE co.COLLATION_NAME = TABLES.TABLE_COLLATION), '') END AS charset, \
              CASE WHEN TABLE_COLLATION IS NULL OR TABLE_COLLATION = 'utf8mb4_0900_ai_ci' THEN '' \
              ELSE TABLE_COLLATION END AS collation \
              FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE()",
    // O default literal volta entre aspas, com a barra quadruplicada: o `normalizar` tira um
    // nível (o escape do information_schema) e o leitor do MySQL tira outro
    colunas: "SELECT TABLE_SCHEMA AS esquema, TABLE_NAME AS tabela, COLUMN_NAME AS nome, \
              CONCAT(COLUMN_TYPE, CASE WHEN c.COLLATION_NAME IS NOT NULL AND c.COLLATION_NAME <> (SELECT t.TABLE_COLLATION \
              FROM information_schema.TABLES t WHERE t.TABLE_SCHEMA = c.TABLE_SCHEMA AND t.TABLE_NAME = c.TABLE_NAME) \
              THEN CONCAT(' COLLATE ', c.COLLATION_NAME) ELSE '' END) AS tipo, \
              IS_NULLABLE AS nulo, \
              CASE WHEN EXTRA LIKE '%STORED GENERATED%' OR EXTRA LIKE '%VIRTUAL GENERATED%' OR COLUMN_DEFAULT IS NULL THEN '' \
              WHEN EXTRA LIKE '%DEFAULT_GENERATED%' THEN COLUMN_DEFAULT \
              WHEN DATA_TYPE IN ('tinyint', 'smallint', 'mediumint', 'int', 'bigint', 'decimal', 'float', 'double', 'bit', 'year') THEN COLUMN_DEFAULT \
              WHEN DATA_TYPE IN ('binary', 'varbinary', 'tinyblob', 'blob', 'mediumblob', 'longblob') AND COLUMN_DEFAULT LIKE '0x%' THEN COLUMN_DEFAULT \
              ELSE CONCAT('''', REPLACE(REPLACE(COLUMN_DEFAULT, '\\\\', '\\\\\\\\\\\\\\\\'), '''', ''''''), '''') END AS padrao, \
              CASE WHEN EXTRA LIKE '%STORED GENERATED%' OR EXTRA LIKE '%VIRTUAL GENERATED%' THEN COALESCE(GENERATION_EXPRESSION, '') ELSE '' END AS gerada, \
              CASE WHEN EXTRA LIKE '%VIRTUAL GENERATED%' THEN 'YES' ELSE '' END AS gerada_virtual, \
              CASE WHEN EXTRA LIKE '%auto_increment%' THEN 'BY DEFAULT' ELSE '' END AS identidade, \
              CASE WHEN EXTRA LIKE '%auto_increment%' THEN (SELECT CAST(t.AUTO_INCREMENT - 1 AS CHAR) FROM information_schema.TABLES t \
              WHERE t.TABLE_SCHEMA = c.TABLE_SCHEMA AND t.TABLE_NAME = c.TABLE_NAME) ELSE '' END AS seq_atual, \
              CASE WHEN EXTRA LIKE '%on update %' THEN TRIM(SUBSTRING(EXTRA, LOCATE('on update ', EXTRA) + 10)) ELSE '' END AS ao_atualizar, \
              CASE WHEN EXTRA LIKE '%INVISIBLE%' THEN 'YES' ELSE 'NO' END AS invisivel, \
              COALESCE(COLUMN_COMMENT, '') AS comentario, ORDINAL_POSITION AS ordem \
              FROM information_schema.COLUMNS c WHERE TABLE_SCHEMA = DATABASE()",
    chaves: "SELECT k.TABLE_SCHEMA AS esquema, k.TABLE_NAME AS tabela, k.COLUMN_NAME AS coluna, \
             t.CONSTRAINT_TYPE AS tipo, k.CONSTRAINT_NAME AS restricao \
             FROM information_schema.KEY_COLUMN_USAGE k \
             JOIN information_schema.TABLE_CONSTRAINTS t ON t.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA \
             AND t.TABLE_NAME = k.TABLE_NAME AND t.CONSTRAINT_NAME = k.CONSTRAINT_NAME \
             WHERE t.CONSTRAINT_TYPE IN ('PRIMARY KEY', 'UNIQUE') AND k.TABLE_SCHEMA = DATABASE()",
    fks: "SELECT k.CONSTRAINT_NAME AS nome, k.TABLE_SCHEMA AS esquema, k.TABLE_NAME AS tabela, k.COLUMN_NAME AS coluna, \
          k.REFERENCED_TABLE_SCHEMA AS ref_esquema, k.REFERENCED_TABLE_NAME AS ref_tabela, \
          k.REFERENCED_COLUMN_NAME AS ref_coluna, k.ORDINAL_POSITION AS posicao, \
          CASE r.DELETE_RULE WHEN 'NO ACTION' THEN '' ELSE r.DELETE_RULE END AS ao_excluir, \
          CASE r.UPDATE_RULE WHEN 'NO ACTION' THEN '' ELSE r.UPDATE_RULE END AS ao_atualizar \
          FROM information_schema.KEY_COLUMN_USAGE k \
          JOIN information_schema.REFERENTIAL_CONSTRAINTS r ON r.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA \
          AND r.CONSTRAINT_NAME = k.CONSTRAINT_NAME AND r.TABLE_NAME = k.TABLE_NAME \
          WHERE k.TABLE_SCHEMA = DATABASE() AND k.REFERENCED_TABLE_NAME IS NOT NULL",
    tipos: None,
    // O CHECK_CLAUSE vem com crases e `_utf8mb4'...'`: o `normalizar` troca pelo texto do app
    regras: Some(
        "SELECT t.TABLE_SCHEMA AS esquema, t.TABLE_NAME AS tabela, c.CONSTRAINT_NAME AS nome, \
         CONCAT('CHECK (', c.CHECK_CLAUSE, ')') AS definicao \
         FROM information_schema.CHECK_CONSTRAINTS c \
         JOIN information_schema.TABLE_CONSTRAINTS t ON t.CONSTRAINT_SCHEMA = c.CONSTRAINT_SCHEMA \
         AND t.CONSTRAINT_NAME = c.CONSTRAINT_NAME AND t.CONSTRAINT_TYPE = 'CHECK' \
         WHERE c.CONSTRAINT_SCHEMA = DATABASE()",
    ),
    // Os índices que não são de PK, único nem FK (esses o MySQL cria com o nome da restrição);
    // o FULLTEXT, o de prefixo e o de expressão levam a definição (para o MySQL de destino)
    indices: Some(
        "SELECT s.TABLE_SCHEMA AS esquema, s.TABLE_NAME AS tabela, s.INDEX_NAME AS nome, \
         CASE WHEN MIN(s.NON_UNIQUE) = 0 THEN 'YES' ELSE 'NO' END AS unico, \
         CASE WHEN MAX(s.INDEX_TYPE) IN ('FULLTEXT', 'SPATIAL') OR MAX(s.SUB_PART) IS NOT NULL OR SUM(s.EXPRESSION IS NOT NULL) > 0 OR SUM(s.COLLATION = 'D') > 0 THEN \
         CONCAT('CREATE ', CASE WHEN MIN(s.NON_UNIQUE) = 0 THEN 'UNIQUE ' WHEN MAX(s.INDEX_TYPE) IN ('FULLTEXT', 'SPATIAL') THEN CONCAT(MAX(s.INDEX_TYPE), ' ') ELSE '' END, \
         'INDEX `', REPLACE(s.INDEX_NAME, '`', '``'), '` ON `', REPLACE(s.TABLE_NAME, '`', '``'), '` (', \
         GROUP_CONCAT(CASE WHEN s.EXPRESSION IS NOT NULL THEN CONCAT('(', CHAR(2), s.EXPRESSION, CHAR(3), ')') \
         ELSE CONCAT('`', REPLACE(s.COLUMN_NAME, '`', '``'), '`', CASE WHEN s.INDEX_TYPE = 'SPATIAL' THEN '' ELSE COALESCE(CONCAT('(', s.SUB_PART, ')'), '') END) END, \
         CASE WHEN s.COLLATION = 'D' THEN ' DESC' ELSE '' END ORDER BY s.SEQ_IN_INDEX SEPARATOR ', '), ')') \
         ELSE '' END AS definicao, \
         COALESCE(CONCAT('[', GROUP_CONCAT(JSON_QUOTE(s.COLUMN_NAME) ORDER BY s.SEQ_IN_INDEX SEPARATOR ','), ']'), '') AS colunas, \
         CASE WHEN SUM(s.COLUMN_NAME IS NULL) > 0 THEN 'YES' ELSE 'NO' END AS expressao \
         FROM information_schema.STATISTICS s \
         WHERE s.TABLE_SCHEMA = DATABASE() AND s.INDEX_NAME <> 'PRIMARY' \
         AND NOT EXISTS (SELECT 1 FROM information_schema.TABLE_CONSTRAINTS t WHERE t.CONSTRAINT_SCHEMA = s.TABLE_SCHEMA \
         AND t.TABLE_NAME = s.TABLE_NAME AND t.CONSTRAINT_NAME = s.INDEX_NAME) \
         GROUP BY s.TABLE_SCHEMA, s.TABLE_NAME, s.INDEX_NAME",
    ),
    // O inventário: cada parte à parte (o MariaDB não tem o SRS_ID; a que falhar fica avisada)
    inventario: &[
        "SELECT CONCAT('restrição ', CASE CONSTRAINT_TYPE WHEN 'PRIMARY KEY' THEN 'p' WHEN 'UNIQUE' THEN 'u' \
         WHEN 'FOREIGN KEY' THEN 'f' WHEN 'CHECK' THEN 'c' ELSE CONSTRAINT_TYPE END) AS tipo, TABLE_SCHEMA AS esquema, \
         CONSTRAINT_NAME AS nome, TABLE_NAME AS tabela, '' AS detalhe \
         FROM information_schema.TABLE_CONSTRAINTS WHERE CONSTRAINT_SCHEMA = DATABASE() \
         UNION ALL \
         SELECT DISTINCT 'índice', s.TABLE_SCHEMA, s.INDEX_NAME, s.TABLE_NAME, '' FROM information_schema.STATISTICS s \
         WHERE s.TABLE_SCHEMA = DATABASE() AND s.INDEX_NAME <> 'PRIMARY' \
         AND NOT EXISTS (SELECT 1 FROM information_schema.TABLE_CONSTRAINTS t WHERE t.CONSTRAINT_SCHEMA = s.TABLE_SCHEMA \
         AND t.TABLE_NAME = s.TABLE_NAME AND t.CONSTRAINT_NAME = s.INDEX_NAME) \
         UNION ALL \
         SELECT CASE TABLE_TYPE WHEN 'VIEW' THEN 'view' ELSE 'tabela' END, TABLE_SCHEMA, TABLE_NAME, '', \
         CASE WHEN CREATE_OPTIONS LIKE '%partitioned%' THEN 'particionada' ELSE '' END \
         FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE() \
         UNION ALL \
         SELECT 'gatilho', TRIGGER_SCHEMA, TRIGGER_NAME, EVENT_OBJECT_TABLE, '' FROM information_schema.TRIGGERS \
         WHERE TRIGGER_SCHEMA = DATABASE() \
         UNION ALL \
         SELECT CASE ROUTINE_TYPE WHEN 'PROCEDURE' THEN 'procedimento' ELSE 'função' END, ROUTINE_SCHEMA, ROUTINE_NAME, '', '' \
         FROM information_schema.ROUTINES WHERE ROUTINE_SCHEMA = DATABASE() \
         UNION ALL \
         SELECT 'evento', EVENT_SCHEMA, EVENT_NAME, '', '' FROM information_schema.EVENTS WHERE EVENT_SCHEMA = DATABASE()",
        "SELECT 'srid' AS tipo, TABLE_SCHEMA AS esquema, COLUMN_NAME AS nome, TABLE_NAME AS tabela, CAST(SRS_ID AS CHAR) AS detalhe \
         FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND SRS_ID IS NOT NULL",
        // MySQL 8: o índice INVISIBLE (o MariaDB chama de IGNORED e não tem a coluna)
        "SELECT DISTINCT 'índice invisível' AS tipo, TABLE_SCHEMA AS esquema, INDEX_NAME AS nome, TABLE_NAME AS tabela, '' AS detalhe \
         FROM information_schema.STATISTICS WHERE TABLE_SCHEMA = DATABASE() AND IS_VISIBLE = 'NO'",
        // O information_schema esconde o que o usuário não pode ver (rotina sem EXECUTE, gatilho
        // sem TRIGGER, evento sem EVENT): sem o privilégio, o inventário fica incompleto
        "SELECT 'privilégio faltando' AS tipo, '' AS esquema, p.o_que AS nome, '' AS tabela, '' AS detalhe FROM ( \
         SELECT 'procedimentos e funções (sem EXECUTE nem SHOW_ROUTINE)' AS o_que, 'EXECUTE,CREATE ROUTINE,ALTER ROUTINE,SHOW_ROUTINE' AS precisa \
         UNION ALL SELECT 'gatilhos (sem TRIGGER)', 'TRIGGER' \
         UNION ALL SELECT 'eventos (sem EVENT)', 'EVENT') AS p \
         WHERE NOT EXISTS (SELECT 1 FROM information_schema.USER_PRIVILEGES u \
         WHERE u.GRANTEE = CONCAT('''', SUBSTRING_INDEX(CURRENT_USER(), '@', 1), '''@''', SUBSTRING_INDEX(CURRENT_USER(), '@', -1), '''') \
         AND FIND_IN_SET(u.PRIVILEGE_TYPE, p.precisa)) \
         AND NOT EXISTS (SELECT 1 FROM information_schema.SCHEMA_PRIVILEGES s \
         WHERE s.GRANTEE = CONCAT('''', SUBSTRING_INDEX(CURRENT_USER(), '@', 1), '''@''', SUBSTRING_INDEX(CURRENT_USER(), '@', -1), '''') \
         AND s.TABLE_SCHEMA = DATABASE() AND FIND_IN_SET(s.PRIVILEGE_TYPE, p.precisa))",
    ],
};
// #endregion

// #region Normalização
/// O texto que o information_schema guardou codificado duas vezes (os bytes UTF-8 lidos como
/// latin1: `ð\u{9f}\u{90}\u{84}` no lugar de 🐄) de volta ao original. Só quando o resultado é
/// UTF-8 válido com caractere de mais de um byte (o "ação" normal fica como está).
pub fn desfazer_mojibake(texto: &str) -> String {
    if !texto.chars().any(|c| ('\u{80}'..='\u{ff}').contains(&c))
        || texto.chars().any(|c| c as u32 > 0xff)
    {
        return texto.to_string();
    }
    let bytes: Vec<u8> = texto.chars().map(|c| c as u32 as u8).collect();
    match String::from_utf8(bytes) {
        Ok(s) if s.chars().any(|c| c.len_utf8() > 1) => s,
        _ => texto.to_string(),
    }
}

/// A expressão do índice (marcada entre \u{2} e \u{3} pela consulta) sem o escape do
/// information_schema (`\'` é a aspa) e sem a dupla codificação; o resto da definição fica.
pub fn expressoes_do_indice(definicao: &str) -> String {
    let mut saida = String::with_capacity(definicao.len());
    let mut resto = definicao;
    while let Some(i) = resto.find('\u{2}') {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        let fim = depois.find('\u{3}').unwrap_or(depois.len());
        let mut chars = desfazer_mojibake(&depois[..fim])
            .chars()
            .collect::<Vec<_>>()
            .into_iter();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(d) = chars.next() {
                    // \\ fica como uma barra escapada (o leitor do MySQL a lê de novo)
                    if d == '\\' {
                        saida.push_str("\\\\");
                    } else {
                        saida.push(d);
                    }
                }
            } else {
                saida.push(c);
            }
        }
        resto = depois.get(fim + 1..).unwrap_or("");
    }
    saida.push_str(resto);
    sem_charset_no_cast(&saida)
}

// `cast(x as char(20) charset utf8mb4)`: o MySQL escreve o charset da conexão, que o parser
// não lê; sem ele o MySQL põe o mesmo de volta
fn sem_charset_no_cast(texto: &str) -> String {
    let mut saida = texto.to_string();
    while let Some(i) = saida.find(" charset ") {
        let depois = &saida[i + " charset ".len()..];
        let fim = depois
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(depois.len());
        if fim == 0 || !depois[fim..].starts_with(')') {
            break;
        }
        saida.replace_range(i..i + " charset ".len() + fim, "");
    }
    saida
}

/// O texto de expressão do catálogo do MySQL no jeito que o resto do app lê: sem o `\'` e o
/// `_utf8mb4'...'` do information_schema e nomes sem crase (aspas duplas se precisam). O `DIV`
/// fica: no MySQL o `/` sempre dá decimal, e os dois não se confundem.
pub fn normalizar(bruto: &str) -> String {
    use sqlparser::dialect::MySqlDialect;
    use sqlparser::tokenizer::{Token, Tokenizer};
    // O information_schema escapa a expressão uma vez com a barra (`\'` é a aspa, `\\` a barra)
    let mut texto = String::with_capacity(bruto.len());
    let mut chars = bruto.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(d) = chars.next() {
                texto.push(d);
            }
        } else {
            texto.push(c);
        }
    }
    let Ok(fichas) = Tokenizer::new(&MySqlDialect {}, &texto).tokenize() else {
        return texto;
    };
    let mut saida = String::new();
    let mut i = 0;
    while i < fichas.len() {
        let f = &fichas[i];
        // `_utf8mb4'x'`: o introdutor de charset sai, o texto fica
        if let Token::Word(w) = f {
            if w.quote_style.is_none()
                && w.value.starts_with('_')
                && matches!(fichas.get(i + 1), Some(Token::SingleQuotedString(_)))
            {
                i += 1;
                continue;
            }
        }
        // `CAST(x AS char charset utf8mb4)`: o charset sai (o tipo fica)
        if let Token::Word(w) = f {
            if w.quote_style.is_none()
                && (w.value.eq_ignore_ascii_case("charset")
                    || w.value.eq_ignore_ascii_case("collate"))
            {
                let mut j = i + 1;
                while matches!(fichas.get(j), Some(Token::Whitespace(_))) {
                    j += 1;
                }
                if matches!(fichas.get(j), Some(Token::Word(_))) {
                    while saida.ends_with(' ') {
                        saida.pop();
                    }
                    i = j + 1;
                    continue;
                }
            }
        }
        match f {
            Token::Word(w) if w.quote_style == Some('`') => {
                let simples = w
                    .value
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
                    && w.value
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && !crate::modulos::banco::reservadas::reservada(&w.value, true)
                    && !crate::modulos::banco::reservadas::reservada(&w.value, false);
                if simples {
                    saida.push_str(&w.value);
                } else {
                    saida.push_str(&format!("\"{}\"", w.value.replace('"', "\"\"")));
                }
            }
            Token::SingleQuotedString(t) => saida.push_str(&format!("'{}'", t.replace('\'', "''"))),
            outro => saida.push_str(&outro.to_string()),
        }
        i += 1;
    }
    saida
}
// #endregion

#[cfg(test)]
mod testes {
    use super::normalizar;

    #[test]
    fn mojibake_e_expressao_do_indice() {
        use super::{desfazer_mojibake, expressoes_do_indice};
        assert_eq!(
            desfazer_mojibake("concat('\u{f0}\u{9f}\u{90}\u{84}')"),
            "concat('🐄')"
        );
        assert_eq!(desfazer_mojibake("ação"), "ação");
        assert_eq!(
            expressoes_do_indice(
                "CREATE INDEX `ix` ON `t` ((\u{2}cast(json_extract(`d`,_utf8mb4\\'$.k\\') as char(20))\u{3}), `q` DESC)"
            ),
            "CREATE INDEX `ix` ON `t` ((cast(json_extract(`d`,_utf8mb4'$.k') as char(20))), `q` DESC)"
        );
    }

    #[test]
    fn texto_do_catalogo_do_mysql() {
        assert_eq!(normalizar("_utf8mb4\\'em aberto\\'"), "'em aberto'");
        assert_eq!(normalizar("(`qtd` DIV 2)"), "(qtd DIV 2)");
        assert_eq!(normalizar("(`Preço` * `qtd`)"), "(\"Preço\" * qtd)");
        assert_eq!(normalizar("(`qtd` >= 0)"), "(qtd >= 0)");
        assert_eq!(normalizar("_utf8mb4'it''s'"), "'it''s'");
        assert_eq!(normalizar("_utf8mb4\\'it\\\\\\'s\\'"), "'it''s'");
        assert_eq!(normalizar("uuid()"), "uuid()");
        // A reservada continua nome (entre aspas), não vira o literal true (QA r18)
        assert_eq!(normalizar("(`true` + `do`)"), "(\"true\" + \"do\")");
        assert_eq!(
            normalizar("cast(now() as char charset utf8mb4)"),
            "cast(now() as char)"
        );
    }
}
