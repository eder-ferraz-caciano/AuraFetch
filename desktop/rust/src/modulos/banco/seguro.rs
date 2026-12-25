//! O que vira SQL no DDL passa por aqui: expressões (default, generated, CHECK), tipos e
//! comandos inteiros são lidos pelo `sqlparser`, conferidos contra uma lista do que é
//! permitido e escritos de novo a partir da árvore. O texto do usuário (do editor, de um .sql
//! importado ou de um JSON salvo) nunca vai direto para o script.
//!
//! Recusado sempre: `;`, comentários (`--`, `/* */`, `#`), `$$`, subconsultas, parâmetros,
//! qualquer símbolo fora dos de expressão e qualquer função fora da lista.

use sqlparser::ast::{
    BinaryOperator, CastKind, Expr, FunctionArg, FunctionArgExpr, FunctionArguments, Ident,
    InTarget, ObjectNamePart, Statement, UnaryOperator, Value,
};
use sqlparser::dialect::{Dialect, MySqlDialect, PostgreSqlDialect};
use sqlparser::parser::Parser;
use sqlparser::tokenizer::{Token, Tokenizer, Whitespace};

use super::ddl::Dialeto;

// #region Uso
/// Onde a expressão vai: muda o que ela pode ler.
#[derive(Clone, Copy, Debug)]
pub enum Uso<'a> {
    /// DEFAULT: só valores e funções da lista (nenhum campo).
    Padrao,
    /// GENERATED / CHECK de tabela: os campos da tabela, comparações e lógica.
    Campos(&'a [String]),
    /// CHECK de domínio: só o VALUE.
    Dominio,
}

/// As funções permitidas (em minúsculas): datas, ids, texto e números simples.
const FUNCOES: &[&str] = &[
    "now",
    "current_timestamp",
    "current_date",
    "current_time",
    "localtimestamp",
    "localtime",
    "statement_timestamp",
    "clock_timestamp",
    "transaction_timestamp",
    "gen_random_uuid",
    "uuid_generate_v4",
    "uuid",
    "nextval",
    "coalesce",
    "nullif",
    "upper",
    "lower",
    "length",
    "char_length",
    "character_length",
    "abs",
    "round",
    "floor",
    "ceil",
    "ceiling",
    "trunc",
    "greatest",
    "least",
    "concat",
    "btrim",
    "ltrim",
    "rtrim",
    "array_length",
    "cardinality",
    "utc_timestamp",
    "curdate",
    "curtime",
    "sysdate",
    "date_trunc",
    "md5",
    "jsonb_build_object",
    "json_build_object",
    "jsonb_build_array",
    "json_build_array",
    "to_jsonb",
    "regexp_like",
];
// #endregion

// #region Fichas
fn dialeto(d: Dialeto) -> Box<dyn Dialect> {
    match d {
        Dialeto::Postgres => Box::new(PostgreSqlDialect {}),
        Dialeto::Mysql => Box::new(MySqlDialect {}),
    }
}

// Os pedaços do texto, só os de expressão; o resto (`;`, comentário, `$$`...) é recusado
fn fichas(texto: &str, d: Dialeto) -> Result<Vec<Token>, String> {
    fichas_com(texto, d, false)
}

// `barra`: aceita a barra invertida no texto do MySQL (o tipo vai como foi lido pelo mesmo
// dialeto; a expressão é reescrita, e a reescrita não escapa a barra)
fn fichas_com(texto: &str, d: Dialeto, barra: bool) -> Result<Vec<Token>, String> {
    if texto
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t' && c != '\r')
    {
        return Err("tem caracteres de controle".into());
    }
    let dia = dialeto(d);
    let fichas = Tokenizer::new(dia.as_ref(), texto)
        .tokenize()
        .map_err(|e| format!("não é SQL válido ({})", e.message))?;
    for f in &fichas {
        let ok = match f {
            Token::Whitespace(Whitespace::Space | Whitespace::Newline | Whitespace::Tab) => true,
            Token::Whitespace(_) => return Err("comentários (-- ou /* */) não valem aqui".into()),
            Token::SemiColon => return Err("o ; não vale aqui (um comando só)".into()),
            Token::DollarQuotedString(_) => return Err("texto entre $$ não vale aqui".into()),
            Token::Word(_)
            | Token::Number(..)
            | Token::SingleQuotedString(_)
            | Token::DoubleQuotedString(_)
            | Token::Comma => true,
            Token::Eq
            | Token::Neq
            | Token::Lt
            | Token::Gt
            | Token::LtEq
            | Token::GtEq
            | Token::Plus
            | Token::Minus
            | Token::Mul
            | Token::Div
            | Token::Mod => true,
            Token::Tilde
            | Token::TildeAsterisk
            | Token::ExclamationMarkTilde
            | Token::ExclamationMarkTildeAsterisk
            | Token::HexStringLiteral(_) => true,
            Token::StringConcat
            | Token::LParen
            | Token::RParen
            | Token::Period
            | Token::DoubleColon
            | Token::LBracket
            | Token::RBracket
            | Token::EOF => true,
            _ => false,
        };
        if !ok {
            return Err(format!("o símbolo {f} não vale aqui"));
        }
        // No MySQL a barra invertida escapa a aspa: o texto poderia continuar depois dela
        if d == Dialeto::Mysql
            && !barra
            && matches!(f, Token::SingleQuotedString(s) | Token::DoubleQuotedString(s) if s.contains('\\'))
        {
            return Err("barra invertida dentro de texto não vale no MySQL".into());
        }
    }
    Ok(fichas)
}
// #endregion

// #region Expressão
/// Lê uma expressão só, confere e devolve escrita de novo (a partir da árvore).
pub fn expressao(texto: &str, d: Dialeto, uso: Uso) -> Result<String, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err("expressão vazia".into());
    }
    let fichas = fichas(texto, d)?;
    let dia = dialeto(d);
    let mut parser = Parser::new(dia.as_ref()).with_tokens(fichas);
    let mut expr = parser
        .parse_expr()
        .map_err(|e| format!("não é uma expressão válida ({e})"))?;
    if parser.peek_token().token != Token::EOF {
        return Err("tem mais de uma expressão (ou parênteses sem par)".into());
    }
    conferir(&mut expr, d, uso)?;
    Ok(expr.to_string())
}

// O nome escrito do jeito do dialeto (aspas duplas no Postgres, crase no MySQL)
fn requotar(i: &mut Ident, d: Dialeto) {
    let simples = i
        .value
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && i.value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    i.quote_style = match (simples && i.quote_style.is_none(), d) {
        (true, _) => None,
        (false, Dialeto::Postgres) => Some('"'),
        (false, Dialeto::Mysql) => Some('`'),
    };
}

// Confere a árvore contra o que é permitido
fn conferir(e: &mut Expr, d: Dialeto, uso: Uso) -> Result<(), String> {
    let logica = !matches!(uso, Uso::Padrao);
    match e {
        Expr::Value(v) => match &v.value {
            Value::Number(..)
            | Value::SingleQuotedString(_)
            | Value::Boolean(_)
            | Value::Null
            | Value::HexStringLiteral(_) => Ok(()),
            Value::EscapedStringLiteral(s) if d == Dialeto::Postgres && !s.contains('\\') => Ok(()),
            outro => Err(format!("o valor {outro} não vale aqui")),
        },
        Expr::Identifier(i) => campo(i, d, uso),
        Expr::CompoundIdentifier(_) => {
            Err("nome com ponto não vale aqui (use só o nome do campo)".into())
        }
        Expr::Nested(x) => conferir(x, d, uso),
        Expr::UnaryOp { op, expr } => match op {
            UnaryOperator::Minus | UnaryOperator::Plus => conferir(expr, d, uso),
            UnaryOperator::Not if logica => conferir(expr, d, uso),
            _ => Err(format!("o operador {op} não vale aqui")),
        },
        Expr::BinaryOp { left, op, right } => {
            let aritmetica = matches!(
                op,
                BinaryOperator::Plus
                    | BinaryOperator::Minus
                    | BinaryOperator::Multiply
                    | BinaryOperator::Divide
                    | BinaryOperator::Modulo
                    | BinaryOperator::StringConcat
                    | BinaryOperator::MyIntegerDivide
            );
            let comparacao = matches!(
                op,
                BinaryOperator::Eq
                    | BinaryOperator::NotEq
                    | BinaryOperator::Lt
                    | BinaryOperator::LtEq
                    | BinaryOperator::Gt
                    | BinaryOperator::GtEq
                    | BinaryOperator::And
                    | BinaryOperator::Or
            ) || matches!(
                op,
                BinaryOperator::PGRegexMatch
                    | BinaryOperator::PGRegexIMatch
                    | BinaryOperator::PGRegexNotMatch
                    | BinaryOperator::PGRegexNotIMatch
            );
            if !(aritmetica || (logica && comparacao)) {
                return Err(format!("o operador {op} não vale aqui"));
            }
            conferir(left, d, uso)?;
            conferir(right, d, uso)
        }
        Expr::Cast {
            kind, expr, format, ..
        } => {
            if format.is_some() || !matches!(kind, CastKind::Cast | CastKind::DoubleColon) {
                return Err("esse tipo de conversão não vale aqui".into());
            }
            conferir(expr, d, uso)
        }
        Expr::TypedString(t) => match &t.value.value {
            Value::SingleQuotedString(_) => Ok(()),
            _ => Err("valor com tipo mal escrito".into()),
        },
        Expr::Array(a) => a.elem.iter_mut().try_for_each(|x| conferir(x, d, uso)),
        Expr::Function(f) => {
            let partes: Vec<String> = f
                .name
                .0
                .iter()
                .map(|p| match p {
                    ObjectNamePart::Identifier(i) => Ok(i.value.to_lowercase()),
                    _ => Err("nome de função estranho".to_string()),
                })
                .collect::<Result<_, _>>()?;
            let nome = match partes.as_slice() {
                [n] => n.clone(),
                [s, n] if s == "pg_catalog" || s == "public" => n.clone(),
                _ => return Err("função com schema não vale aqui".into()),
            };
            if !FUNCOES.contains(&nome.as_str()) {
                return Err(format!("a função {nome}() não está entre as permitidas"));
            }
            if f.uses_odbc_syntax
                || !matches!(f.parameters, FunctionArguments::None)
                || !f.within_group.is_empty()
                || f.filter.is_some()
                || f.null_treatment.is_some()
                || f.over.is_some()
            {
                return Err(format!("{nome}() com cláusulas extras não vale aqui"));
            }
            match &mut f.args {
                FunctionArguments::None => Ok(()),
                FunctionArguments::List(lista)
                    if lista.duplicate_treatment.is_none() && lista.clauses.is_empty() =>
                {
                    for a in lista.args.iter_mut() {
                        match a {
                            FunctionArg::Unnamed(FunctionArgExpr::Expr(x)) => conferir(x, d, uso)?,
                            _ => return Err(format!("argumento de {nome}() mal escrito")),
                        }
                    }
                    Ok(())
                }
                _ => Err(format!("argumentos de {nome}() mal escritos")),
            }
        }
        Expr::IsNull(x)
        | Expr::IsNotNull(x)
        | Expr::IsTrue(x)
        | Expr::IsFalse(x)
        | Expr::IsNotTrue(x)
        | Expr::IsNotFalse(x)
            if logica =>
        {
            conferir(x, d, uso)
        }
        Expr::Between {
            expr, low, high, ..
        } if logica => {
            conferir(expr, d, uso)?;
            conferir(low, d, uso)?;
            conferir(high, d, uso)
        }
        Expr::In {
            expr,
            target: InTarget::List(lista),
            ..
        } if logica => {
            conferir(expr, d, uso)?;
            lista.iter_mut().try_for_each(|x| conferir(x, d, uso))
        }
        Expr::Like {
            expr,
            pattern,
            escape_char: None,
            any: false,
            ..
        }
        | Expr::ILike {
            expr,
            pattern,
            escape_char: None,
            any: false,
            ..
        } if logica => {
            conferir(expr, d, uso)?;
            conferir(pattern, d, uso)
        }
        Expr::AnyOp {
            left,
            compare_op,
            right,
            ..
        }
        | Expr::AllOp {
            left,
            compare_op,
            right,
        } if logica
            && matches!(
                compare_op,
                BinaryOperator::Eq
                    | BinaryOperator::NotEq
                    | BinaryOperator::Lt
                    | BinaryOperator::LtEq
                    | BinaryOperator::Gt
                    | BinaryOperator::GtEq
            ) =>
        {
            conferir(left, d, uso)?;
            conferir(right, d, uso)
        }
        Expr::Subquery(_) | Expr::Exists { .. } | Expr::In { .. } => {
            Err("subconsulta (SELECT) não vale aqui".into())
        }
        _ => Err("essa construção não vale aqui".into()),
    }
}

// Um nome solto na expressão: campo da tabela (generated/CHECK) ou VALUE (domínio)
fn campo(i: &mut Ident, d: Dialeto, uso: Uso) -> Result<(), String> {
    match uso {
        Uso::Padrao => Err(format!(
            "o default não pode usar {} (nem outros campos)",
            i.value
        )),
        Uso::Dominio if i.value.eq_ignore_ascii_case("value") && i.quote_style.is_none() => Ok(()),
        Uso::Dominio => Err(format!("a regra do domínio só usa VALUE, não {}", i.value)),
        Uso::Campos(nomes) => {
            let existe = nomes.iter().any(|n| {
                if i.quote_style.is_some() {
                    *n == i.value
                } else {
                    n.eq_ignore_ascii_case(&i.value)
                }
            });
            if !existe {
                return Err(format!("{} não é campo da tabela", i.value));
            }
            // Sem aspas o banco põe em minúsculas: o nome guardado vale como foi escrito
            if let Some(n) = nomes
                .iter()
                .find(|n| n.eq_ignore_ascii_case(&i.value))
                .filter(|_| i.quote_style.is_none())
            {
                i.value = if n.chars().any(|c| c.is_uppercase()) {
                    i.value.to_lowercase()
                } else {
                    n.clone()
                };
            }
            requotar(i, d);
            Ok(())
        }
    }
}

/// Se a expressão divide (o `/` fora de texto).
pub fn tem_divisao(texto: &str) -> bool {
    Tokenizer::new(&PostgreSqlDialect {}, texto)
        .tokenize()
        .is_ok_and(|f| f.contains(&Token::Div))
}

/// As regras de um domínio (`CHECK (...) CHECK (...)`), cada uma conferida e reescrita.
pub fn regras_dominio(texto: &str, d: Dialeto) -> Result<Vec<String>, String> {
    let fichas = fichas(texto, d)?;
    let dia = dialeto(d);
    let mut parser = Parser::new(dia.as_ref()).with_tokens(fichas);
    let mut regras = Vec::new();
    while parser.peek_token().token != Token::EOF {
        if !parser.parse_keyword(sqlparser::keywords::Keyword::CHECK) {
            return Err("a regra do domínio é CHECK (expressão)".into());
        }
        let mut e = parser
            .parse_expr()
            .map_err(|e| format!("regra mal escrita ({e})"))?;
        conferir(&mut e, d, Uso::Dominio)?;
        let texto = e.to_string();
        regras.push(if texto.starts_with('(') {
            format!("CHECK {texto}")
        } else {
            format!("CHECK ({texto})")
        });
    }
    Ok(regras)
}
// #endregion

// #region Tipo
/// Confere um tipo (`varchar(80)`, `numeric(10,2)`, `timestamp with time zone`, `text[]`,
/// `public.tipo_animal`, `ENUM('a','b')`): só pedaços de tipo, e um tipo inteiro só. Devolve o
/// texto como veio (ele já é exatamente um tipo).
pub fn tipo(texto: &str, d: Dialeto) -> Result<String, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err("tipo vazio".into());
    }
    let fichas = fichas_com(texto, d, true)?;
    if fichas.iter().any(|f| {
        matches!(
            f,
            Token::Eq
                | Token::Neq
                | Token::Lt
                | Token::Gt
                | Token::LtEq
                | Token::GtEq
                | Token::Plus
                | Token::Mul
                | Token::Div
                | Token::Mod
                | Token::StringConcat
                | Token::DoubleColon
        )
    }) {
        return Err(format!("\"{texto}\" não é um tipo"));
    }
    // Alguns tipos o parser de um dialeto não conhece (o `int unsigned` do MySQL lido no PG,
    // o `serial`): tenta o do destino e o genérico
    let tentar = |dia: &dyn Dialect| -> bool {
        let mut p = Parser::new(dia).with_tokens(fichas.clone());
        p.parse_data_type().is_ok() && p.peek_token().token == Token::EOF
    };
    if tentar(dialeto(d).as_ref()) || tentar(&sqlparser::dialect::GenericDialect {}) {
        Ok(texto.to_string())
    } else {
        Err(format!("\"{texto}\" não é um tipo só"))
    }
}
// #endregion

// #region Comandos
/// Os comandos que o DDL pode ter.
fn comando_permitido(s: &Statement, texto: &str) -> bool {
    match s {
        Statement::CreateTable(_)
        | Statement::CreateIndex(_)
        | Statement::CreateType { .. }
        | Statement::CreateDomain(_)
        | Statement::CreateSchema { .. }
        | Statement::Comment { .. } => true,
        // Só o ADD CONSTRAINT das FKs
        Statement::AlterTable(a) => a
            .operations
            .iter()
            .all(|o| matches!(o, sqlparser::ast::AlterTableOperation::AddConstraint { .. })),
        // Só o setval que continua a identidade
        Statement::Query(_) => texto
            .trim_start()
            .to_lowercase()
            .starts_with("select setval(pg_get_serial_sequence("),
        _ => false,
    }
}

/// Confere um comando do DDL: exatamente um, e de um tipo permitido.
pub fn comando(texto: &str, d: Dialeto) -> Result<(), String> {
    let dia = dialeto(d);
    let fichas = Tokenizer::new(dia.as_ref(), texto)
        .tokenize()
        .map_err(|e| e.message)?;
    // Comentário dentro do comando só o /* */ que o próprio DDL escreve (sem quebra de linha)
    for f in &fichas {
        match f {
            Token::Whitespace(Whitespace::SingleLineComment { .. }) => {
                return Err("comentário -- dentro do comando".into());
            }
            Token::DollarQuotedString(_) => return Err("$$ dentro do comando".into()),
            Token::SemiColon => {}
            _ => {}
        }
    }
    let comandos = Parser::parse_sql(dia.as_ref(), texto).map_err(|e| e.to_string())?;
    match comandos.as_slice() {
        [s] if comando_permitido(s, texto) => Ok(()),
        [_] => Err("comando fora dos que o DDL gera".into()),
        v => Err(format!("{} comandos onde devia haver um", v.len())),
    }
}

/// Divide o script nos comandos (nos `;` de fora de aspas e comentários), cada um com o seu
/// `;`. As linhas de comentário entre eles ficam de fora.
pub fn dividir(script: &str) -> Vec<(usize, usize)> {
    let c: Vec<char> = script.chars().collect();
    let bytes: Vec<usize> = script
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(script.len()))
        .collect();
    let mut saida = Vec::new();
    let mut inicio: Option<usize> = None;
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '-' if c.get(i + 1) == Some(&'-') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                inicio.get_or_insert(i);
                i += 2;
                while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
                continue;
            }
            q @ ('\'' | '"' | '`') => {
                inicio.get_or_insert(i);
                i += 1;
                while i < c.len() {
                    if c[i] == q {
                        if c.get(i + 1) == Some(&q) {
                            i += 2;
                            continue;
                        }
                        break;
                    }
                    i += 1;
                }
                i += 1;
                continue;
            }
            ';' => {
                if let Some(s) = inicio.take() {
                    saida.push((bytes[s], bytes[i + 1]));
                }
            }
            x if x.is_whitespace() => {}
            _ => {
                inicio.get_or_insert(i);
            }
        }
        i += 1;
    }
    if let Some(s) = inicio {
        saida.push((bytes[s], script.len()));
    }
    saida
}

/// Texto que vai dentro de um comentário do script: sem quebra de linha (que sairia do `--`)
/// nem `*/` (que fecharia o `/* */`).
pub fn comentario(texto: &str) -> String {
    texto
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .replace("*/", "* /")
        .replace("/*", "/ *")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recusa_cada_payload_do_qa() {
        for d in [Dialeto::Postgres, Dialeto::Mysql] {
            for p in [
                "'a'); DROP TABLE x;--",
                "'a'; select pg_sleep(5)",
                "1; select pg_sleep(5)",
                "(select max(id) from x)",
                "$$a$$",
                "1 -- comentário",
                "1 /* x */",
                "now()) stored; drop table x",
                "'a'))",
                "((1)",
                "pg_sleep(5)",
                "exists (select 1)",
                "1 in (select 1)",
                "current_setting('x')",
                "$1",
                "'a' || (select 'b')",
                "lower(nome) over ()",
            ] {
                assert!(expressao(p, d, Uso::Padrao).is_err(), "{d:?}: {p}");
                assert!(
                    expressao(p, d, Uso::Campos(&["a".into(), "nome".into()])).is_err(),
                    "{d:?} campos: {p}"
                );
            }
        }
        assert!(
            expressao("'a\\'", Dialeto::Mysql, Uso::Padrao).is_err(),
            "a barra que escapa a aspa no MySQL"
        );
    }

    #[test]
    fn aceita_e_reescreve_o_que_e_seguro() {
        let pg = |s: &str| expressao(s, Dialeto::Postgres, Uso::Padrao).unwrap();
        assert_eq!(pg("'em aberto'"), "'em aberto'");
        assert_eq!(pg("'it''s'"), "'it''s'");
        assert_eq!(pg("now()"), "now()");
        assert_eq!(
            pg("nextval('x_id_seq'::regclass)"),
            "nextval('x_id_seq'::REGCLASS)"
        );
        assert_eq!(pg("-1.5"), "-1.5");
        assert_eq!(
            pg("'bovino'::cadastro.tipo_animal"),
            "'bovino'::cadastro.tipo_animal"
        );
        assert_eq!(pg("CURRENT_TIMESTAMP"), "CURRENT_TIMESTAMP");
        assert!(
            expressao("a", Dialeto::Postgres, Uso::Padrao).is_err(),
            "default não lê campo"
        );
        let campos = ["preco".to_string(), "Qtd".to_string()];
        assert_eq!(
            expressao("preco * \"Qtd\"", Dialeto::Postgres, Uso::Campos(&campos)).unwrap(),
            "preco * \"Qtd\""
        );
        assert_eq!(
            expressao("preco * `Qtd`", Dialeto::Mysql, Uso::Campos(&campos)).unwrap(),
            "preco * `Qtd`"
        );
        assert!(expressao("outro + 1", Dialeto::Postgres, Uso::Campos(&campos)).is_err());
        assert_eq!(
            regras_dominio("CHECK ((VALUE > (0)::numeric))", Dialeto::Postgres).unwrap(),
            ["CHECK ((VALUE > (0)::NUMERIC))"]
        );
        assert!(regras_dominio("CHECK (VALUE > 0)); drop table x", Dialeto::Postgres).is_err());
    }

    #[test]
    fn tipos() {
        assert!(
            tipo("ENUM('a\\\\', 'b''c')", Dialeto::Mysql).is_ok(),
            "a barra escapada do enum no MySQL"
        );
        for t in [
            "varchar(80)",
            "numeric(10, 2)",
            "timestamp with time zone",
            "text[]",
            "public.tipo_animal",
            "\"Tipo X\"",
            "serial",
            "double precision",
            "int unsigned",
        ] {
            assert!(
                tipo(t, Dialeto::Postgres).is_ok() || tipo(t, Dialeto::Mysql).is_ok(),
                "{t}"
            );
        }
        for t in [
            "text); drop table x; --",
            "int default 1",
            "int, b int",
            "text /* x */",
            "int primary key",
            "text not null",
        ] {
            assert!(
                tipo(t, Dialeto::Postgres).is_err() && tipo(t, Dialeto::Mysql).is_err(),
                "{t}"
            );
        }
    }

    #[test]
    fn comandos_e_divisao() {
        let script = "-- topo; com ponto e vírgula\nCREATE TABLE a (b text DEFAULT 'x;y');\n-- meio\nCOMMENT ON TABLE a IS 'c; d';\n";
        let partes: Vec<&str> = dividir(script)
            .into_iter()
            .map(|(i, f)| &script[i..f])
            .collect();
        assert_eq!(
            partes,
            [
                "CREATE TABLE a (b text DEFAULT 'x;y');",
                "COMMENT ON TABLE a IS 'c; d';"
            ]
        );
        assert!(comando(partes[0], Dialeto::Postgres).is_ok());
        assert!(comando("DROP TABLE x;", Dialeto::Postgres).is_err());
        assert!(comando("CREATE TABLE a (b int); DROP TABLE a;", Dialeto::Postgres).is_err());
        assert!(comando("SELECT pg_sleep(5);", Dialeto::Postgres).is_err());
        assert_eq!(comentario("a\n DROP */ x"), "a  DROP * / x");
    }
}
// #endregion
