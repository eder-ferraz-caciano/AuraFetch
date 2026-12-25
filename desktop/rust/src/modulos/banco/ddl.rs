//! O DDL do diagrama: `CREATE TABLE` para PostgreSQL ou MySQL, com PK, únicos, comentários e as
//! FKs reais no fim (`ALTER TABLE ... ADD CONSTRAINT`, o que funciona mesmo com ciclos). Os
//! tipos vêm de outro banco são traduzidos (serial ↔ AUTO_INCREMENT, boolean, jsonb...).

use crate::modulos::banco::modelo::{Coluna, Diagrama, Tabela};

// #region Tipos
/// O banco de destino do DDL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialeto {
    Postgres,
    Mysql,
}
// #endregion

// #region Geração
// O script inteiro: schemas, tabelas e as FKs (as inferidas não entram: não existem no banco)
pub fn gerar(diagrama: &Diagrama, dialeto: Dialeto) -> String {
    let mut sql = String::new();
    let titulo = if diagrama.nome.is_empty() { "diagrama".to_string() } else { diagrama.nome.clone() };
    sql.push_str(&format!("-- DDL gerado pelo AuraFetch ({}) a partir de \"{titulo}\"\n\n", rotulo(dialeto)));
    let tabelas: Vec<&Tabela> = diagrama.tabelas.iter().filter(|t| !t.view).collect();

    if dialeto == Dialeto::Postgres {
        let mut schemas: Vec<&str> = tabelas.iter().map(|t| t.schema.as_str()).filter(|s| !s.is_empty() && *s != "public").collect();
        schemas.sort();
        schemas.dedup();
        for s in &schemas {
            sql.push_str(&format!("CREATE SCHEMA IF NOT EXISTS {};\n", ident(s, dialeto)));
        }
        if !schemas.is_empty() {
            sql.push('\n');
        }
    }

    for tabela in &tabelas {
        sql.push_str(&criar_tabela(tabela, dialeto));
        sql.push('\n');
    }

    let fks: Vec<_> = diagrama.ligacoes.iter().filter(|l| !l.inferida).collect();
    for (i, l) in fks.iter().enumerate() {
        let (Some(de), Some(para)) = (diagrama.tabela(&l.de), diagrama.tabela(&l.para)) else {
            continue;
        };
        let nome = if l.nome.is_empty() { format!("fk_{}_{}", de.nome, i + 1) } else { l.nome.clone() };
        sql.push_str(&format!(
            "ALTER TABLE {} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {} ({});\n",
            nome_tabela(de, dialeto),
            ident(&nome, dialeto),
            lista(&l.de_colunas, dialeto),
            nome_tabela(para, dialeto),
            lista(&l.para_colunas, dialeto),
        ));
    }
    sql
}

// O CREATE TABLE de uma tabela, com os comentários (inline no MySQL, COMMENT ON no Postgres)
fn criar_tabela(tabela: &Tabela, dialeto: Dialeto) -> String {
    let nome = nome_tabela(tabela, dialeto);
    let mut linhas: Vec<String> = tabela.colunas.iter().map(|c| format!("    {}", coluna(c, dialeto))).collect();
    let pks: Vec<String> = tabela.colunas.iter().filter(|c| c.pk).map(|c| c.nome.clone()).collect();
    if !pks.is_empty() {
        linhas.push(format!("    PRIMARY KEY ({})", lista(&pks, dialeto)));
    }
    let mut sql = format!("CREATE TABLE {nome} (\n{}\n)", linhas.join(",\n"));
    if dialeto == Dialeto::Mysql && !tabela.comentario.is_empty() {
        sql.push_str(&format!(" COMMENT = {}", texto(&tabela.comentario)));
    }
    sql.push_str(";\n");
    if dialeto == Dialeto::Postgres {
        if !tabela.comentario.is_empty() {
            sql.push_str(&format!("COMMENT ON TABLE {nome} IS {};\n", texto(&tabela.comentario)));
        }
        for c in tabela.colunas.iter().filter(|c| !c.comentario.is_empty()) {
            sql.push_str(&format!("COMMENT ON COLUMN {nome}.{} IS {};\n", ident(&c.nome, dialeto), texto(&c.comentario)));
        }
    }
    sql
}

// Uma linha de campo: nome, tipo, NOT NULL, UNIQUE, DEFAULT (e o comentário no MySQL)
fn coluna(c: &Coluna, dialeto: Dialeto) -> String {
    let (tipo, autoincremento) = traduzir_tipo(&c.tipo, &c.padrao, dialeto);
    let mut partes = vec![ident(&c.nome, dialeto), tipo];
    if !c.nulo || c.pk {
        partes.push("NOT NULL".into());
    }
    if autoincremento && dialeto == Dialeto::Mysql {
        partes.push("AUTO_INCREMENT".into());
    }
    if c.unico && !c.pk {
        partes.push("UNIQUE".into());
    }
    let padrao = c.padrao.trim();
    if !padrao.is_empty() && !autoincremento {
        partes.push(format!("DEFAULT {padrao}"));
    }
    if dialeto == Dialeto::Mysql && !c.comentario.is_empty() {
        partes.push(format!("COMMENT {}", texto(&c.comentario)));
    }
    partes.join(" ")
}
// #endregion

// #region Tipos entre bancos
// O tipo no banco de destino, e se o campo é autoincremento (serial, nextval, AUTO_INCREMENT)
pub fn traduzir_tipo(tipo: &str, padrao: &str, dialeto: Dialeto) -> (String, bool) {
    let t = tipo.trim().to_lowercase();
    let auto = t.contains("serial") || padrao.to_lowercase().contains("nextval(") || t.contains("auto_increment") || t.contains("identity");
    let base = t.replace("auto_increment", "").replace("unsigned", "").trim().to_string();
    let parenteses = base.find('(').map(|i| base[i..].to_string()).unwrap_or_default();
    let raiz = base.split('(').next().unwrap_or("").trim().to_string();
    let traduzido = match dialeto {
        Dialeto::Postgres => match raiz.as_str() {
            _ if auto && (raiz.contains("big") || raiz == "bigserial") => "bigserial".to_string(),
            _ if auto => "serial".to_string(),
            "tinyint" if parenteses == "(1)" => "boolean".into(),
            "tinyint" | "smallint" => "smallint".into(),
            "int" | "integer" | "mediumint" => "integer".into(),
            "bigint" => "bigint".into(),
            "datetime" => "timestamp".into(),
            "double" => "double precision".into(),
            "float" => "real".into(),
            "longtext" | "mediumtext" | "tinytext" => "text".into(),
            "blob" | "longblob" | "mediumblob" | "tinyblob" => "bytea".into(),
            "json" => "jsonb".into(),
            "char" if parenteses == "(36)" => "uuid".into(),
            _ => base.clone(),
        },
        Dialeto::Mysql => match raiz.as_str() {
            "serial" | "serial4" => "INT".into(),
            "bigserial" | "serial8" => "BIGINT".into(),
            "smallserial" => "SMALLINT".into(),
            "integer" | "int4" | "int" => "INT".into(),
            "int8" | "bigint" => "BIGINT".into(),
            "int2" | "smallint" => "SMALLINT".into(),
            "boolean" | "bool" => "TINYINT(1)".into(),
            "text" => "TEXT".into(),
            "character varying" | "varchar" => if parenteses.is_empty() { "VARCHAR(255)".into() } else { format!("VARCHAR{parenteses}") },
            "character" | "char" => format!("CHAR{}", if parenteses.is_empty() { "(1)" } else { &parenteses }),
            "uuid" => "CHAR(36)".into(),
            "jsonb" | "json" => "JSON".into(),
            "bytea" => "LONGBLOB".into(),
            "double precision" | "float8" => "DOUBLE".into(),
            "real" | "float4" => "FLOAT".into(),
            "numeric" | "decimal" => format!("DECIMAL{parenteses}"),
            r if r.starts_with("timestamp") => "DATETIME".into(),
            r if r.starts_with("time") => "TIME".into(),
            "date" => "DATE".into(),
            "inet" | "cidr" => "VARCHAR(45)".into(),
            _ => base.to_uppercase(),
        },
    };
    let traduzido = if traduzido.is_empty() { "text".to_string() } else { traduzido };
    (traduzido, auto)
}
// #endregion

// #region Auxiliares
// O nome do banco no cabeçalho
fn rotulo(dialeto: Dialeto) -> &'static str {
    match dialeto {
        Dialeto::Postgres => "PostgreSQL",
        Dialeto::Mysql => "MySQL",
    }
}

// O nome da tabela com o schema (no Postgres, fora o public; o MySQL não usa)
fn nome_tabela(tabela: &Tabela, dialeto: Dialeto) -> String {
    if dialeto == Dialeto::Postgres && !tabela.schema.is_empty() && tabela.schema != "public" {
        format!("{}.{}", ident(&tabela.schema, dialeto), ident(&tabela.nome, dialeto))
    } else {
        ident(&tabela.nome, dialeto)
    }
}

// Um identificador entre aspas só quando precisa (maiúsculas, espaço, palavra reservada)
pub fn ident(nome: &str, dialeto: Dialeto) -> String {
    let simples = nome.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && nome.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !RESERVADAS.contains(&nome);
    if simples {
        return nome.to_string();
    }
    match dialeto {
        Dialeto::Postgres => format!("\"{}\"", nome.replace('"', "\"\"")),
        Dialeto::Mysql => format!("`{}`", nome.replace('`', "``")),
    }
}

// Uma lista de campos entre vírgulas
fn lista(nomes: &[String], dialeto: Dialeto) -> String {
    nomes.iter().map(|n| ident(n, dialeto)).collect::<Vec<_>>().join(", ")
}

// Um texto SQL entre aspas simples
fn texto(valor: &str) -> String {
    format!("'{}'", valor.replace('\'', "''"))
}

/// Palavras que precisam de aspas como nome (as mais comuns nos dois bancos).
const RESERVADAS: &[&str] = &[
    "user", "order", "group", "table", "select", "where", "from", "to", "desc", "asc", "key", "index", "default", "check", "references",
    "primary", "foreign", "unique", "column", "constraint", "limit", "offset", "range", "rank", "values", "value", "date", "time",
    "timestamp", "interval", "end", "case", "when", "then", "else", "and", "or", "not", "null", "in", "is", "like", "between", "all",
];
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::Ligacao;

    // Diagrama com cliente e pedido (FK real) e uma inferida que não entra no DDL
    fn exemplo() -> Diagrama {
        let id = Coluna { nome: "id".into(), tipo: "integer".into(), pk: true, padrao: "nextval('cliente_id_seq'::regclass)".into(), ..Default::default() };
        let cliente = Tabela {
            schema: "public".into(),
            nome: "cliente".into(),
            comentario: "Quem compra".into(),
            colunas: vec![
                id.clone(),
                Coluna { nome: "email".into(), tipo: "character varying(120)".into(), unico: true, nulo: true, ..Default::default() },
                Coluna { nome: "ativo".into(), tipo: "boolean".into(), nulo: true, padrao: "true".into(), comentario: "D'água".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let pedido = Tabela {
            schema: "vendas".into(),
            nome: "Pedido".into(),
            colunas: vec![id, Coluna { nome: "cliente_id".into(), tipo: "integer".into(), nulo: true, ..Default::default() }],
            ..Default::default()
        };
        Diagrama {
            nome: "loja".into(),
            tabelas: vec![cliente, pedido],
            ligacoes: vec![
                Ligacao { nome: "fk_pedido_cliente".into(), de: "vendas.Pedido".into(), de_colunas: vec!["cliente_id".into()], para: "public.cliente".into(), para_colunas: vec!["id".into()], inferida: false },
                Ligacao { de: "vendas.Pedido".into(), de_colunas: vec!["x".into()], para: "public.cliente".into(), inferida: true, ..Default::default() },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn postgres() {
        let sql = gerar(&exemplo(), Dialeto::Postgres);
        assert!(sql.contains("CREATE SCHEMA IF NOT EXISTS vendas;"));
        assert!(sql.contains("CREATE TABLE cliente (\n    id serial NOT NULL,"));
        assert!(sql.contains("email character varying(120) UNIQUE,"));
        assert!(sql.contains("ativo boolean DEFAULT true"));
        assert!(sql.contains("COMMENT ON COLUMN cliente.ativo IS 'D''água';"));
        assert!(sql.contains("CREATE TABLE vendas.\"Pedido\""));
        assert!(sql.contains("ALTER TABLE vendas.\"Pedido\" ADD CONSTRAINT fk_pedido_cliente FOREIGN KEY (cliente_id) REFERENCES cliente (id);"));
        assert_eq!(sql.matches("FOREIGN KEY").count(), 1, "a inferida não entra");
    }

    #[test]
    fn mysql() {
        let sql = gerar(&exemplo(), Dialeto::Mysql);
        assert!(sql.contains("id INT NOT NULL AUTO_INCREMENT,"));
        assert!(sql.contains("email VARCHAR(120) UNIQUE"));
        assert!(sql.contains("ativo TINYINT(1) DEFAULT true COMMENT 'D''água'"));
        assert!(sql.contains(") COMMENT = 'Quem compra';"));
        assert!(sql.contains("CREATE TABLE `Pedido`"));
        assert!(!sql.contains("CREATE SCHEMA"));
    }

    #[test]
    fn identificadores() {
        assert_eq!(ident("user", Dialeto::Postgres), "\"user\"");
        assert_eq!(ident("nome_completo", Dialeto::Mysql), "nome_completo");
        assert_eq!(ident("a`b", Dialeto::Mysql), "`a``b`");
    }
}
// #endregion
