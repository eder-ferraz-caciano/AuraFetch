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
    // As IMMUTABLE padrão do Postgres que aparecem em colunas calculadas lidas do catálogo
    "initcap",
    "replace",
    "substr",
    "left",
    "right",
    "lpad",
    "rpad",
    "translate",
    "split_part",
    "regexp_replace",
    "reverse",
    "repeat",
    "strpos",
    "sqrt",
    "cbrt",
    "power",
    "pow",
    "mod",
    "sign",
    "exp",
    "ln",
    "log",
    "log10",
    "div",
    "octet_length",
    "bit_length",
    "ascii",
    "chr",
    "to_hex",
    "sha256",
    "concat_ws",
    "format",
    "make_date",
    "num_nonnulls",
    "num_nulls",
    "jsonb_extract_path_text",
    "json_extract_path_text",
    "array_to_string",
    "string_to_array",
    "array_position",
    "array_append",
    "array_cat",
    "array_prepend",
    "width_bucket",
    "gcd",
    "lcm",
    "scale",
    "trim_scale",
    "starts_with",
    "unaccent",
    "date_part",
    "isfinite",
    "radians",
    "degrees",
    "pi",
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
        .map_err(|e| {
            if e.message.contains("comment") {
                "comentários (-- ou /* */) não valem aqui".to_string()
            } else {
                format!("não é SQL válido ({})", e.message)
            }
        })?;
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
            Token::Caret
            | Token::Ampersand
            | Token::Pipe
            | Token::Sharp
            | Token::ShiftLeft
            | Token::ShiftRight => true,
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
    // No MySQL a barra é lida como escape pelo tokenizador do próprio MySQL, e a reescrita
    // dobra a barra de volta (ver `conferir`)
    let fichas = fichas_com(texto, d, true)?;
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
        // O texto no MySQL sai com a barra dobrada (lá ela escapa; o Display não dobra)
        Expr::Value(v)
            if d == Dialeto::Mysql
                && matches!(&v.value, Value::SingleQuotedString(t) if t.contains('\\')) =>
        {
            if let Value::SingleQuotedString(t) = &mut v.value {
                *t = t.replace('\\', "\\\\");
            }
            Ok(())
        }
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
            UnaryOperator::Minus | UnaryOperator::Plus | UnaryOperator::BitwiseNot => {
                conferir(expr, d, uso)
            }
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
                    | BinaryOperator::PGExp
                    | BinaryOperator::BitwiseAnd
                    | BinaryOperator::BitwiseOr
                    | BinaryOperator::PGBitwiseXor
                    | BinaryOperator::PGBitwiseShiftLeft
                    | BinaryOperator::PGBitwiseShiftRight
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
        // CASE, SUBSTRING, TRIM, EXTRACT, POSITION, CEIL/FLOOR e IS DISTINCT FROM: cada parte
        // conferida
        Expr::Case {
            operand,
            conditions,
            else_result,
            ..
        } => {
            if let Some(o) = operand {
                conferir(o, d, uso)?;
            }
            for w in conditions.iter_mut() {
                conferir(&mut w.condition, d, uso)?;
                conferir(&mut w.result, d, uso)?;
            }
            if let Some(e) = else_result {
                conferir(e, d, uso)?;
            }
            Ok(())
        }
        Expr::Substring {
            expr,
            substring_from,
            substring_for,
            ..
        } => {
            conferir(expr, d, uso)?;
            for x in [substring_from, substring_for].into_iter().flatten() {
                conferir(x, d, uso)?;
            }
            Ok(())
        }
        Expr::Trim {
            expr,
            trim_what,
            trim_characters,
            ..
        } => {
            conferir(expr, d, uso)?;
            if let Some(w) = trim_what {
                conferir(w, d, uso)?;
            }
            for x in trim_characters.iter_mut().flatten() {
                conferir(x, d, uso)?;
            }
            Ok(())
        }
        Expr::Extract { expr, .. } | Expr::Ceil { expr, .. } | Expr::Floor { expr, .. } => {
            conferir(expr, d, uso)
        }
        Expr::Position { expr, r#in } => {
            conferir(expr, d, uso)?;
            conferir(r#in, d, uso)
        }
        Expr::IsDistinctFrom(a, b) | Expr::IsNotDistinctFrom(a, b) if logica => {
            conferir(a, d, uso)?;
            conferir(b, d, uso)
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

/// Só a conferência dos pedaços (`;`, comentário, `$$`, símbolos): para a
/// mensagem certa antes das outras regras do editor.
pub fn pedacos_validos(texto: &str) -> Result<(), String> {
    // Pelo Postgres: o MySQL leria `$a$` como nome (lá o $ vale em nome)
    fichas_com(texto, Dialeto::Postgres, true).map(|_| ())
}

/// Se a expressão concatena com `||` (fora de texto).
pub fn tem_concatenacao(texto: &str) -> bool {
    Tokenizer::new(&PostgreSqlDialect {}, texto)
        .tokenize()
        .is_ok_and(|f| f.contains(&Token::StringConcat))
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
/// O tipo e o COLLATE separados (`varchar(10) COLLATE "C"` → `varchar(10)`, `"C"`).
pub fn separar_collate(texto: &str) -> (String, Option<String>) {
    let minusculo = texto.to_lowercase();
    match minusculo.rfind(" collate ") {
        Some(i) => (
            texto[..i].trim().to_string(),
            Some(texto[i + 9..].trim().to_string()),
        ),
        None => (texto.trim().to_string(), None),
    }
}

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
        if p.parse_data_type().is_err() {
            return false;
        }
        // `COLLATE "C"` (ou `pg_catalog."default"`) depois do tipo: um nome e mais nada
        if p.parse_keyword(sqlparser::keywords::Keyword::COLLATE)
            && p.parse_object_name(false).map_or(true, |n| n.0.len() > 2)
        {
            return false;
        }
        p.peek_token().token == Token::EOF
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

// #region Índice
/// Um `CREATE INDEX` lido do banco ou do `.sql`, reconstruído pela árvore: o nome é o do
/// diagrama, a tabela é FORÇOSAMENTE a dona (`destino`, já escrita para o dialeto), as
/// expressões e o WHERE passam pela mesma conferência das outras expressões (lista de funções,
/// sem subconsulta, só campos da tabela) e o INCLUDE e o WITH (fillfactor...) ficam.
pub fn indice(
    definicao: &str,
    dono: (&str, &str),
    destino: &str,
    nome: &str,
    campos: &[String],
    d: Dialeto,
) -> Result<String, String> {
    use sqlparser::ast::{IndexType, ObjectName};
    let dia = dialeto(d);
    let texto = definicao.trim().trim_end_matches(';');
    let fichas = Tokenizer::new(dia.as_ref(), texto)
        .tokenize()
        .map_err(|e| format!("não é SQL válido ({})", e.message))?;
    if fichas.iter().any(|f| {
        matches!(
            f,
            Token::SemiColon
                | Token::DollarQuotedString(_)
                | Token::Whitespace(
                    Whitespace::SingleLineComment { .. } | Whitespace::MultiLineComment(_)
                )
        )
    }) {
        return Err("tem ; comentário ou $$".into());
    }
    let comandos = Parser::parse_sql(dia.as_ref(), texto)
        .map_err(|e| format!("não é um CREATE INDEX ({e})"))?;
    let [Statement::CreateIndex(ci)] = comandos.as_slice() else {
        return Err("não é exatamente um CREATE INDEX".into());
    };
    let mut ci = ci.clone();
    // A tabela do índice tem de ser a dona (o schema pode faltar, ou ser o public)
    let partes: Vec<(String, bool)> = ci
        .table_name
        .0
        .iter()
        .map(|p| match p {
            ObjectNamePart::Identifier(i) => Ok((i.value.clone(), i.quote_style.is_some())),
            _ => Err("nome de tabela estranho".to_string()),
        })
        .collect::<Result<_, _>>()?;
    let igual = |(v, citado): &(String, bool), alvo: &str| {
        if *citado {
            v == alvo
        } else {
            v.eq_ignore_ascii_case(alvo)
        }
    };
    let dona = match partes.as_slice() {
        [t] => igual(t, dono.1),
        [s, t] => {
            igual(t, dono.1) && (igual(s, dono.0) || (dono.0.is_empty() && igual(s, "public")))
        }
        _ => false,
    };
    if !dona {
        return Err(format!(
            "o índice é de outra tabela ({}), não de {}",
            ci.table_name, dono.1
        ));
    }
    if !ci.index_options.is_empty() || !ci.alter_options.is_empty() {
        return Err("opções de índice fora das conhecidas".into());
    }
    if matches!(ci.using, Some(IndexType::Custom(_))) {
        return Err("método de índice desconhecido".into());
    }
    let uso = Uso::Campos(campos);
    for c in ci.columns.iter_mut() {
        conferir(&mut c.column.expr, d, uso)?;
        if c.column.with_fill.is_some() {
            return Err("WITH FILL não vale aqui".into());
        }
        if let Some(classe) = &c.operator_class {
            if classe.0.len() > 2
                || classe
                    .0
                    .iter()
                    .any(|p| !matches!(p, ObjectNamePart::Identifier(_)))
            {
                return Err("classe de operador estranha".into());
            }
        }
    }
    if ci.columns.is_empty() {
        return Err("índice sem campos".into());
    }
    for i in ci.include.iter_mut() {
        campo(i, d, uso)?;
    }
    if let Some(p) = ci.predicate.as_mut() {
        conferir(p, d, uso)?;
    }
    // WITH: só parâmetro = número ou on/off dos conhecidos
    const PARAMETROS: &[&str] = &[
        "fillfactor",
        "fastupdate",
        "deduplicate_items",
        "pages_per_range",
        "buffering",
        "gin_pending_list_limit",
        "autosummarize",
    ];
    for w in &ci.with {
        let ok = match w {
            Expr::BinaryOp {
                left,
                op: BinaryOperator::Eq,
                right,
            } => {
                matches!(left.as_ref(), Expr::Identifier(i) if PARAMETROS.contains(&i.value.to_lowercase().as_str()))
                    && matches!(right.as_ref(), Expr::Value(v) if matches!(v.value, Value::Number(..) | Value::Boolean(_) | Value::SingleQuotedString(_)))
                    || matches!(right.as_ref(), Expr::Identifier(i) if ["on", "off", "true", "false", "auto"].contains(&i.value.to_lowercase().as_str()))
            }
            _ => false,
        };
        if !ok {
            return Err(format!("opção WITH {w} não vale aqui"));
        }
    }
    ci.concurrently = false;
    ci.if_not_exists = false;
    let mut p = Parser::new(dia.as_ref())
        .try_with_sql(destino)
        .map_err(|e| e.to_string())?;
    ci.table_name = p.parse_object_name(false).map_err(|e| e.to_string())?;
    let mut n = Parser::new(dia.as_ref())
        .try_with_sql(nome)
        .map_err(|e| e.to_string())?;
    ci.name = Some(n.parse_object_name(false).map_err(|e| e.to_string())?)
        .filter(|o: &ObjectName| o.0.len() == 1);
    if ci.name.is_none() {
        return Err("nome do índice estranho".into());
    }
    Ok(format!("{};", Statement::CreateIndex(ci)))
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
    fn calculadas_do_catalogo_do_postgres() {
        let campos = ["x".to_string(), "a".to_string(), "n".to_string()];
        for e in [
            "initcap(x)",
            "replace(x, '\\', '/')",
            "(~ a)",
            "(n ^ 2)",
            "CASE WHEN (a > 0) THEN 'p' ELSE 'n' END",
            "substring(x from 1 for 2)",
            "upper(btrim(x))",
            "(a & 3) | 1",
        ] {
            assert!(
                expressao(e, Dialeto::Postgres, Uso::Campos(&campos)).is_ok(),
                "{e}: {:?}",
                expressao(e, Dialeto::Postgres, Uso::Campos(&campos))
            );
        }
        assert!(
            expressao(
                "CASE WHEN (select 1) = 1 THEN 1 END",
                Dialeto::Postgres,
                Uso::Campos(&campos)
            )
            .is_err()
        );
    }

    #[test]
    fn barra_no_mysql_sai_escapada() {
        assert_eq!(
            expressao(r"upper('\\x')", Dialeto::Mysql, Uso::Padrao).unwrap(),
            r"upper('\\x')"
        );
        assert_eq!(
            expressao(r"'\''", Dialeto::Mysql, Uso::Padrao).unwrap(),
            "''''"
        );
        assert!(expressao(r"'a\'", Dialeto::Mysql, Uso::Padrao).is_err());
    }

    #[test]
    fn tipos() {
        assert!(tipo("character varying(10) collate \"C\"", Dialeto::Postgres).is_ok());
        assert!(tipo("text collate \"C\"; drop table x", Dialeto::Postgres).is_err());
        assert_eq!(
            separar_collate("varchar(10) COLLATE \"C\""),
            ("varchar(10)".to_string(), Some("\"C\"".to_string()))
        );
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
