//! O que vira SQL no DDL passa por aqui: expressões (default, generated, CHECK), tipos e
//! comandos inteiros são lidos pelo `sqlparser`, conferidos contra uma lista do que é
//! permitido e escritos de novo a partir da árvore. O texto do usuário (do editor, de um .sql
//! importado ou de um JSON salvo) nunca vai direto para o script.
//!
//! Recusado sempre: `;`, comentários (`--`, `/* */`, `#`), `$$`, subconsultas, parâmetros,
//! qualquer símbolo fora dos de expressão e qualquer função fora da lista.

use sqlparser::ast::{
    BinaryOperator, CastKind, Expr, FunctionArg, FunctionArgExpr, FunctionArguments, Ident,
    InTarget, ObjectNamePart, Query, SelectItem, SetExpr, Statement, TableFactor, UnaryOperator,
    Value,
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
    /// USING/WITH CHECK de política (Postgres): os campos, o usuário da sessão
    /// (`CURRENT_USER`, `SESSION_USER`) e o `current_setting`; e a subconsulta simples
    /// (`campo IN (SELECT x FROM t WHERE ...)`, `EXISTS (...)`) sobre uma das tabelas dadas
    /// (schema, nome, campos).
    Politica(&'a [String], &'a [(String, String, Vec<String>)]),
}

/// O que uma política pode usar além das funções de sempre.
const FUNCOES_POLITICA: &[&str] = &[
    "current_user",
    "session_user",
    "current_role",
    "current_setting",
];

/// As funções nativas do MySQL que valem só no MySQL (puras: texto, número, data; nenhuma
/// lê ou escreve dados, nem tem efeito fora da expressão).
const FUNCOES_MYSQL: &[&str] = &[
    "locate",
    "instr",
    "position",
    "substring",
    "substring_index",
    "mid",
    "lcase",
    "ucase",
    "trim",
    "space",
    "field",
    "find_in_set",
    "elt",
    "char",
    "ord",
    "hex",
    "unhex",
    "bin",
    "oct",
    "conv",
    "if",
    "ifnull",
    "isnull",
    "truncate",
    "crc32",
    "sha1",
    "sha2",
    "from_base64",
    "to_base64",
    "year",
    "month",
    "day",
    "dayofmonth",
    "dayofweek",
    "dayofyear",
    "hour",
    "minute",
    "second",
    "week",
    "weekday",
    "quarter",
    "date",
    "time",
    "date_format",
    "str_to_date",
    "datediff",
    "timestampdiff",
    "date_add",
    "date_sub",
    "last_day",
    "makedate",
    "json_valid",
    "json_type",
    "json_length",
    "json_contains",
    "json_contains_path",
    "json_depth",
    "json_keys",
    "json_search",
    "regexp_instr",
    "regexp_substr",
    "strcmp",
    "insert",
    "export_set",
    "make_set",
    "soundex",
    "inet_aton",
    "inet6_aton",
    "is_ipv4",
    "is_ipv6",
    "is_uuid",
    "bit_count",
];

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
    // O ESCAPE do LIKE e o SIMILAR TO como o catálogo do Postgres os devolve
    "like_escape",
    "similar_to_escape",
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
    "to_tsvector",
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
            // B'0101': o literal de bits (só 0 e 1), igual nos dois bancos
            Token::SingleQuotedByteStringLiteral(b) => b.chars().all(|c| c == '0' || c == '1'),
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
            // O -> / ->> do JSON (a chave é texto, conferido como os outros)
            Token::Arrow | Token::LongArrow => true,
            // O LIKE/ILIKE como o catálogo do Postgres o devolve (`~~`, `!~~*`) e o caminho
            // JSON (`#>`, `#>>`)
            Token::DoubleTilde
            | Token::DoubleTildeAsterisk
            | Token::ExclamationMarkDoubleTilde
            | Token::ExclamationMarkDoubleTildeAsterisk
            | Token::HashArrow
            | Token::HashLongArrow => true,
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
            return Err(format!(
                "o símbolo {} não vale aqui",
                forma_do_usuario(&f.to_string())
            ));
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
// #region Papéis do destino
// O GRANT e o POLICY para papéis que podem não existir no destino: um bloco DO de forma fixa
// que monta a lista só com os papéis que existem (na ordem de origem) e roda o comando por
// EXECUTE; sem nenhum, só um WARNING. Um GRANT/POLICY para papel inexistente não vale para
// ninguém, então deixá-lo de fora não muda o efeito, e o script segue sem erro.
const GUARDA_1: &str = "DO $aurafetch$ DECLARE papeis text; BEGIN SELECT string_agg(CASE WHEN n IN ('PUBLIC', 'CURRENT_USER', 'CURRENT_ROLE', 'SESSION_USER') THEN n ELSE quote_ident(n) END, ', ' ORDER BY i) INTO papeis FROM unnest(ARRAY[";
const GUARDA_2: &str = "]::text[]) WITH ORDINALITY AS u(n, i) WHERE n IN ('PUBLIC', 'CURRENT_USER', 'CURRENT_ROLE', 'SESSION_USER') OR EXISTS (SELECT FROM pg_roles WHERE rolname = n); IF papeis IS NULL THEN RAISE WARNING 'AuraFetch: nenhum destes papéis existe no destino, ficou de fora: %', ";
const GUARDA_3: &str = "; ELSE EXECUTE ";
const GUARDA_4: &str = " || papeis || ";
const GUARDA_5: &str = "; END IF; END $aurafetch$";

/// `prefixo` + os papéis que existirem + `sufixo`, no bloco de forma fixa. O comando com um
/// papel qualquer no lugar passa pela conferência antes.
/// PUBLIC e os papéis da sessão (`CURRENT_USER`...): palavras do SQL, não nomes de papel.
pub fn papel_palavra(p: &str) -> Option<&'static str> {
    ["PUBLIC", "CURRENT_USER", "CURRENT_ROLE", "SESSION_USER"]
        .into_iter()
        .find(|k| p.eq_ignore_ascii_case(k))
}

pub fn com_papeis(prefixo: &str, papeis: &[String], sufixo: &str) -> Result<String, String> {
    if papeis.is_empty() {
        return Err("sem papéis".into());
    }
    for t in std::iter::once(prefixo)
        .chain(papeis.iter().map(String::as_str))
        .chain([sufixo])
    {
        if t.contains("$aurafetch$") || t.contains('\0') {
            return Err("texto com $aurafetch$ ou NUL".into());
        }
    }
    comando(
        &format!("{prefixo}\"aurafetch_papel\"{sufixo}"),
        Dialeto::Postgres,
    )?;
    let lista: Vec<String> = papeis
        .iter()
        .map(|p| literal(p, Dialeto::Postgres))
        .collect();
    let pre = literal(prefixo, Dialeto::Postgres);
    Ok(format!(
        "{GUARDA_1}{}{GUARDA_2}{pre}{GUARDA_3}{pre}{GUARDA_4}{}{GUARDA_5};",
        lista.join(", "),
        literal(sufixo, Dialeto::Postgres)
    ))
}

// Lê um literal '...' (aspas dobradas) do começo; devolve o valor e o resto
fn ler_literal(t: &str) -> Option<(String, &str)> {
    let mut chars = t.strip_prefix('\'')?.char_indices();
    let corpo = &t[1..];
    let mut valor = String::new();
    while let Some((i, c)) = chars.next() {
        if c == '\'' {
            if corpo[i + 1..].starts_with('\'') {
                valor.push('\'');
                chars.next();
                continue;
            }
            return Some((valor, &corpo[i + 1..]));
        }
        valor.push(c);
    }
    None
}

// Confere o bloco: lê as partes, monta de novo pela `com_papeis` e exige o mesmo texto
fn conferir_com_papeis(texto: &str) -> Result<(), String> {
    let recusa = || "bloco DO fora da forma que o DDL escreve".to_string();
    let t = texto.trim().trim_end_matches(';').trim_end();
    let mut resto = t.strip_prefix(GUARDA_1).ok_or_else(recusa)?;
    let mut papeis = Vec::new();
    loop {
        let (p, r) = ler_literal(resto).ok_or_else(recusa)?;
        papeis.push(p);
        if let Some(r) = r.strip_prefix(", ") {
            resto = r;
        } else {
            resto = r;
            break;
        }
    }
    let resto = resto.strip_prefix(GUARDA_2).ok_or_else(recusa)?;
    let (prefixo, resto) = ler_literal(resto).ok_or_else(recusa)?;
    let resto = resto.strip_prefix(GUARDA_3).ok_or_else(recusa)?;
    let (_, resto) = ler_literal(resto).ok_or_else(recusa)?;
    let resto = resto.strip_prefix(GUARDA_4).ok_or_else(recusa)?;
    let (sufixo, resto) = ler_literal(resto).ok_or_else(recusa)?;
    if resto != GUARDA_5 {
        return Err(recusa());
    }
    let refeito = com_papeis(&prefixo, &papeis, &sufixo)?;
    if refeito.trim_end_matches(';') != t {
        return Err(recusa());
    }
    Ok(())
}
// #endregion

// #region Literais de texto
// O Display do sqlparser não serve para escrever texto: ele toma `\'` e `''` dentro do valor
// por "já escapados" e não dobra a aspa, e o valor `\'; drop` sai `'\'; drop'` (que no
// Postgres fecha o texto e no MySQL deixa a aspa solta). Cada texto da árvore vira uma marca
// sem aspa nem barra; depois do Display, a marca volta escrita por `literal`.
const MARCA_INICIO: char = '\u{E000}';
const MARCA_FIM: char = '\u{E001}';
thread_local! {
    static LITERAIS: std::cell::RefCell<(u64, std::collections::HashMap<u64, String>)> =
        std::cell::RefCell::new((0, std::collections::HashMap::new()));
}

/// O texto escrito como literal do dialeto: no Postgres, `'...'` com a aspa dobrada (a barra é
/// um caractere comum, com o standard_conforming_strings ligado, como o pg_dump também supõe);
/// no MySQL, a barra dobrada, a aspa dobrada e o NUL como `\0`.
pub fn literal(t: &str, d: Dialeto) -> String {
    match d {
        Dialeto::Postgres => format!("'{}'", t.replace('\'', "''")),
        Dialeto::Mysql => format!(
            "'{}'",
            t.replace('\\', "\\\\")
                .replace('\'', "''")
                .replace('\0', "\\0")
        ),
    }
}

// Guarda o texto e devolve a marca que fica no lugar dele na árvore
fn marcar(t: &str, d: Dialeto) -> Result<String, String> {
    if t.contains(MARCA_INICIO) || t.contains(MARCA_FIM) {
        return Err("caractere reservado (U+E000/U+E001) dentro do texto".into());
    }
    if d == Dialeto::Postgres && t.contains('\0') {
        return Err("o Postgres não aceita o caractere NUL dentro do texto".into());
    }
    LITERAIS.with(|l| {
        let mut l = l.borrow_mut();
        l.0 += 1;
        let n = l.0;
        l.1.insert(n, literal(t, d));
        Ok(format!("{MARCA_INICIO}{n}{MARCA_FIM}"))
    })
}

/// Troca as marcas (`'<marca>'`, como o Display escreve) pelos literais guardados.
fn restaurar(texto: String) -> String {
    if !texto.contains(MARCA_INICIO) {
        return texto;
    }
    LITERAIS.with(|l| {
        let mut l = l.borrow_mut();
        let mut saida = String::with_capacity(texto.len());
        let mut resto = texto.as_str();
        while let Some(i) = resto.find(&format!("'{MARCA_INICIO}")) {
            saida.push_str(&resto[..i]);
            let depois = &resto[i + 1 + MARCA_INICIO.len_utf8()..];
            let fim = depois.find(MARCA_FIM);
            let numero = fim.and_then(|f| depois[..f].parse::<u64>().ok());
            match (fim, numero.and_then(|n| l.1.remove(&n))) {
                (Some(f), Some(lit)) if depois[f + MARCA_FIM.len_utf8()..].starts_with('\'') => {
                    saida.push_str(&lit);
                    resto = &depois[f + MARCA_FIM.len_utf8() + 1..];
                }
                // A marca fora do lugar (não deve acontecer): o texto sai sem ela, e a
                // conferência do script recusa o que não for SQL válido
                _ => {
                    saida.push('\'');
                    resto = depois;
                }
            }
        }
        saida.push_str(resto);
        saida
    })
}

// A ficha escrita de volta em texto (o texto entre aspas por `literal`)
fn ficha_em_texto(f: &Token, d: Dialeto) -> String {
    match f {
        Token::SingleQuotedString(t) => literal(t, d),
        outro => outro.to_string(),
    }
}
// #endregion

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
    Ok(restaurar(expr.to_string()))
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
        // O texto vira marca; o `restaurar` escreve o literal certo depois do Display
        Expr::Value(v) => match &v.value {
            Value::SingleQuotedString(t) => {
                v.value = Value::SingleQuotedString(marcar(&t.clone(), d)?);
                Ok(())
            }
            Value::EscapedStringLiteral(t) if d == Dialeto::Postgres => {
                v.value = Value::SingleQuotedString(marcar(&t.clone(), d)?);
                Ok(())
            }
            Value::Number(..) | Value::Boolean(_) | Value::Null | Value::HexStringLiteral(_) => {
                Ok(())
            }
            Value::SingleQuotedByteStringLiteral(b) if b.chars().all(|c| c == '0' || c == '1') => {
                Ok(())
            }
            outro => Err(format!("o valor {outro} não vale aqui")),
        },
        Expr::Identifier(i) => campo(i, d, uso),
        // Dentro da subconsulta da política: `tabela.campo` da tabela de dentro (como o
        // pg_get_expr escreve) é o campo; o nome de dentro vence o de fora, como no SQL
        Expr::CompoundIdentifier(v)
            if v.len() == 2
                && SUB_TABELA.with(|s| {
                    s.borrow().as_ref().is_some_and(|(t, campos)| {
                        let igual = |i: &Ident, n: &str| {
                            if i.quote_style.is_some() {
                                i.value == n
                            } else {
                                i.value.eq_ignore_ascii_case(n)
                            }
                        };
                        igual(&v[0], t) && campos.iter().any(|c| igual(&v[1], c))
                    })
                }) =>
        {
            let c = v[1].clone();
            *e = Expr::Identifier(c);
            conferir(e, d, uso)
        }
        Expr::CompoundIdentifier(_) => {
            Err("nome com ponto não vale aqui (use só o nome do campo)".into())
        }
        Expr::Nested(x) => conferir(x, d, uso),
        Expr::UnaryOp { op, expr } => match op {
            UnaryOperator::Minus | UnaryOperator::Plus | UnaryOperator::BitwiseNot => {
                conferir(expr, d, uso)
            }
            UnaryOperator::Not if logica => conferir(expr, d, uso),
            _ => Err(format!(
                "o operador {} não vale aqui",
                forma_do_usuario(&op.to_string())
            )),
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
                    | BinaryOperator::Arrow
                    | BinaryOperator::LongArrow
                    | BinaryOperator::HashArrow
                    | BinaryOperator::HashLongArrow
                    | BinaryOperator::BitwiseXor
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
                    | BinaryOperator::PGLikeMatch
                    | BinaryOperator::PGILikeMatch
                    | BinaryOperator::PGNotLikeMatch
                    | BinaryOperator::PGNotILikeMatch
            );
            if !(aritmetica || (logica && comparacao)) {
                return Err(format!(
                    "o operador {} não vale aqui",
                    forma_do_usuario(&op.to_string())
                ));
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
        Expr::Collate { expr, collation } => {
            if collation.0.len() > 2
                || collation
                    .0
                    .iter()
                    .any(|p| !matches!(p, ObjectNamePart::Identifier(_)))
            {
                return Err("collation estranha".into());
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
            // MySQL: as funções de JSON do índice de expressão (`json_unquote(json_extract(..))`)
            let json_mysql = d == Dialeto::Mysql
                && matches!(
                    nome.as_str(),
                    "json_extract" | "json_unquote" | "json_object" | "json_array" | "json_quote"
                )
                || d == Dialeto::Postgres
                    && matches!(nome.as_str(), "jsonb_build_object" | "jsonb_build_array");
            let nativa_mysql = d == Dialeto::Mysql && FUNCOES_MYSQL.contains(&nome.as_str());
            if !FUNCOES.contains(&nome.as_str())
                && !json_mysql
                && !nativa_mysql
                && !(matches!(uso, Uso::Politica(..)) && FUNCOES_POLITICA.contains(&nome.as_str()))
            {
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
            escape_char,
            any: false,
            ..
        }
        | Expr::ILike {
            expr,
            pattern,
            escape_char,
            any: false,
            ..
        } if logica => {
            conferir(expr, d, uso)?;
            if let Some(e) = escape_char {
                conferir(e, d, uso)?;
            }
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
        // Política: a subconsulta simples sobre uma tabela conhecida
        Expr::In {
            expr,
            target: InTarget::Subquery(q),
            global: false,
            ..
        } if matches!(uso, Uso::Politica(..)) => {
            conferir(expr, d, uso)?;
            subconsulta(q, d, uso, true)
        }
        Expr::Exists { subquery, .. } if matches!(uso, Uso::Politica(..)) => {
            subconsulta(subquery, d, uso, false)
        }
        Expr::Subquery(q) if matches!(uso, Uso::Politica(..)) => subconsulta(q, d, uso, true),
        Expr::Subquery(_) | Expr::Exists { .. } | Expr::In { .. } => {
            Err("subconsulta (SELECT) não vale aqui".into())
        }
        // INTERVAL 7 DAY / INTERVAL '7 days': o valor é número ou texto
        Expr::Interval(iv) => {
            let simples = iv.last_field.is_none()
                && matches!(&*iv.value, Expr::Value(v) if matches!(
                    v.value,
                    sqlparser::ast::Value::Number(..) | sqlparser::ast::Value::SingleQuotedString(_)
                ));
            if simples {
                conferir(&mut iv.value, d, uso)
            } else {
                Err("esse intervalo não vale aqui".into())
            }
        }
        _ => Err("essa construção não vale aqui".into()),
    }
}

// A subconsulta da política: um SELECT de uma tabela só (das conhecidas), sem junção, sem
// WITH, sem agrupamento nem ORDER/LIMIT; os campos e o WHERE conferidos como os da política
// (os da tabela de fora e os da tabela de dentro). `uma_coluna`: o IN e o (SELECT) pedem um
// campo só; no EXISTS vale qualquer lista (ou `1`)
thread_local! {
    // A tabela da subconsulta que está sendo conferida (o nome e os campos)
    static SUB_TABELA: std::cell::RefCell<Option<(String, Vec<String>)>> =
        const { std::cell::RefCell::new(None) };
}

fn subconsulta(q: &mut Query, d: Dialeto, uso: Uso, uma_coluna: bool) -> Result<(), String> {
    let Uso::Politica(fora, tabelas) = uso else {
        return Err("subconsulta (SELECT) não vale aqui".into());
    };
    let recusa = || Err("subconsulta que não é um SELECT simples de uma tabela".to_string());
    if q.with.is_some()
        || q.order_by.is_some()
        || q.limit_clause.is_some()
        || q.fetch.is_some()
        || !q.locks.is_empty()
        || q.for_clause.is_some()
        || q.settings.is_some()
        || q.format_clause.is_some()
        || !q.pipe_operators.is_empty()
    {
        return recusa();
    }
    let SetExpr::Select(sel) = q.body.as_mut() else {
        return recusa();
    };
    let vazio = sel.optimizer_hints.is_empty()
        && sel.distinct.is_none()
        && sel.select_modifiers.is_none()
        && sel.top.is_none()
        && sel.exclude.is_none()
        && sel.into.is_none()
        && sel.lateral_views.is_empty()
        && sel.prewhere.is_none()
        && sel.connect_by.is_empty()
        && matches!(&sel.group_by, sqlparser::ast::GroupByExpr::Expressions(g, m) if g.is_empty() && m.is_empty())
        && sel.cluster_by.is_empty()
        && sel.distribute_by.is_empty()
        && sel.sort_by.is_empty()
        && sel.having.is_none()
        && sel.named_window.is_empty()
        && sel.qualify.is_none()
        && sel.value_table_mode.is_none()
        && sel.from.len() == 1
        && sel.from[0].joins.is_empty();
    if !vazio {
        return recusa();
    }
    let TableFactor::Table {
        name,
        alias,
        args: None,
        with_hints,
        version: None,
        with_ordinality: false,
        partitions,
        json_path: None,
        sample: None,
        index_directives,
        ..
    } = &mut sel.from[0].relation
    else {
        return recusa();
    };
    if alias.is_some()
        || !with_hints.is_empty()
        || !partitions.is_empty()
        || !index_directives.is_empty()
    {
        return Err("a subconsulta da política não pode ter apelido nem opções na tabela".into());
    }
    let mut partes = Vec::new();
    for p in name.0.iter_mut() {
        match p {
            ObjectNamePart::Identifier(i) => partes.push(i),
            _ => return recusa(),
        }
    }
    let igual = |i: &Ident, n: &str| {
        if i.quote_style.is_some() {
            i.value == n
        } else {
            i.value.eq_ignore_ascii_case(n)
        }
    };
    let achada = match partes.as_slice() {
        [t] => tabelas
            .iter()
            .filter(|(s, n, _)| igual(t, n) && (s.is_empty() || s == "public"))
            .collect::<Vec<_>>(),
        [s, t] => tabelas
            .iter()
            .filter(|(sc, n, _)| {
                igual(t, n) && (igual(s, sc) || sc.is_empty() && igual(s, "public"))
            })
            .collect(),
        _ => return Err("nome de tabela estranho na subconsulta".into()),
    };
    let [(_, nome_dentro, campos_dentro)] = achada.as_slice() else {
        return Err("a subconsulta usa uma tabela que não está no diagrama".into());
    };
    let antes = SUB_TABELA.with(|s| s.replace(Some((nome_dentro.clone(), campos_dentro.clone()))));
    let r = conferir_select(sel, d, fora, tabelas, campos_dentro, uma_coluna);
    SUB_TABELA.with(|s| *s.borrow_mut() = antes);
    r
}

fn conferir_select(
    sel: &mut sqlparser::ast::Select,
    d: Dialeto,
    fora: &[String],
    tabelas: &[(String, String, Vec<String>)],
    campos_dentro: &[String],
    uma_coluna: bool,
) -> Result<(), String> {
    let TableFactor::Table { name, .. } = &mut sel.from[0].relation else {
        return Err("subconsulta que não é um SELECT simples de uma tabela".into());
    };
    let partes: Vec<&mut Ident> = name
        .0
        .iter_mut()
        .filter_map(|p| match p {
            ObjectNamePart::Identifier(i) => Some(i),
            _ => None,
        })
        .collect();
    for p in partes {
        requotar(p, d);
    }
    let todos: Vec<String> = campos_dentro.iter().chain(fora.iter()).cloned().collect();
    let dentro = Uso::Politica(&todos, tabelas);
    if uma_coluna && sel.projection.len() != 1 {
        return Err("a subconsulta do IN tem de devolver um campo só".into());
    }
    for item in sel.projection.iter_mut() {
        match item {
            SelectItem::UnnamedExpr(e) => conferir(e, d, dentro)?,
            _ => return Err("a subconsulta da política só lista campos (sem *, sem AS)".into()),
        }
    }
    if let Some(w) = sel.selection.as_mut() {
        conferir(w, d, dentro)?;
    }
    Ok(())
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
        Uso::Politica(..)
            if i.quote_style.is_none()
                && FUNCOES_POLITICA.contains(&i.value.to_lowercase().as_str()) =>
        {
            Ok(())
        }
        Uso::Campos(nomes) | Uso::Politica(nomes, _) => {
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

/// O que o Postgres não aceita numa coluna calculada (tem de ser IMMUTABLE): concat (é
/// STABLE), as funções de tempo, e o `CAST(… AS CHAR)` do MySQL, que lá é char(1) e cortaria.
pub fn imutavel_pg(texto: &str) -> Result<(), String> {
    let fichas = fichas_com(texto, Dialeto::Postgres, true)?;
    let palavras: Vec<String> = fichas
        .iter()
        .filter_map(|f| match f {
            Token::Word(w) if w.quote_style.is_none() => Some(w.value.to_lowercase()),
            _ => None,
        })
        .collect();
    if let Some(w) = palavras.iter().find(|w| {
        VOLATEIS.contains(&w.as_str()) || matches!(w.as_str(), "concat" | "concat_ws" | "to_char")
    }) {
        return Err(format!("{w}() não é IMMUTABLE no Postgres"));
    }
    if palavras
        .windows(2)
        .any(|w| w[0] == "as" && (w[1] == "char" || w[1] == "character"))
    {
        let sem_tamanho = !texto.to_lowercase().replace(' ', "").contains("aschar(");
        if sem_tamanho {
            return Err("CAST(… AS CHAR) no Postgres é char(1) e cortaria o texto".into());
        }
    }
    Ok(())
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
        let texto = restaurar(e.to_string());
        regras.push(if texto.starts_with('(') {
            format!("CHECK {texto}")
        } else {
            format!("CHECK ({texto})")
        });
    }
    Ok(regras)
}
// #endregion

/// Um nome de uma palavra só (ENGINE, charset, collation): letras, dígitos e `_`.
pub fn nome_simples(nome: &str) -> Result<String, String> {
    let n = nome.trim();
    if !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        Ok(n.to_string())
    } else {
        Err(format!(
            "\"{}\" não é um nome simples",
            n.chars().take(40).collect::<String>()
        ))
    }
}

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
        // O ADD CONSTRAINT das FKs e a segurança por linha (ligar e forçar)
        Statement::AlterTable(a) => a.operations.iter().all(|o| {
            matches!(
                o,
                sqlparser::ast::AlterTableOperation::AddConstraint { .. }
                    | sqlparser::ast::AlterTableOperation::EnableRowLevelSecurity
                    | sqlparser::ast::AlterTableOperation::ForceRowLevelSecurity
            )
        }),
        // A extensão só se não existir; a política da tabela
        Statement::CreateExtension(e) => e.if_not_exists && !e.cascade,
        Statement::CreatePolicy(_) => true,
        // GRANT de privilégio de tabela (nunca de papel a papel, nem de outro tipo de objeto)
        Statement::Grant(g) => {
            matches!(g.objects, Some(sqlparser::ast::GrantObjects::Tables(_)))
                && matches!(g.privileges, sqlparser::ast::Privileges::Actions(_))
                && g.as_grantor.is_none()
                && g.granted_by.is_none()
        }
        // Só o setval que continua a identidade
        Statement::Query(_) => {
            texto
                .trim_start()
                .to_lowercase()
                .starts_with("select setval(pg_get_serial_sequence(")
                || (texto
                    .trim_start()
                    .to_lowercase()
                    .starts_with("select setval('")
                    && matches!(s, Statement::Query(q) if q.to_string().matches('(').count() == 1))
        }
        Statement::CreateSequence { .. } => true,
        _ => false,
    }
}

/// Confere um comando do DDL: exatamente um, e de um tipo permitido.
pub fn comando(texto: &str, d: Dialeto) -> Result<(), String> {
    // O bloco que o DDL escreve para GRANT/POLICY a papéis do destino: só a forma exata
    if d == Dialeto::Postgres && texto.trim_start().starts_with("DO $aurafetch$") {
        return conferir_com_papeis(texto);
    }
    let dia = dialeto(d);
    let fichas = Tokenizer::new(dia.as_ref(), texto)
        .tokenize()
        .map_err(|e| e.message)?;
    // O que o parser não lê e o DDL do Postgres gera, conferido pela forma exata
    if d == Dialeto::Postgres && forma_postgres(&fichas) {
        return Ok(());
    }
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
    // MySQL: o CREATE FULLTEXT/SPATIAL INDEX (que o parser não lê) é conferido como um
    // CREATE INDEX comum, sem a palavra
    let palavras: Vec<String> = fichas
        .iter()
        .filter(|f| !matches!(f, Token::Whitespace(_)))
        .take(3)
        .map(|f| f.to_string().to_uppercase())
        .collect();
    // MySQL: o INVISIBLE no fim do CREATE INDEX (que o parser não lê) sai para a leitura
    let sem_invisivel;
    let texto = if d == Dialeto::Mysql && palavras.first().map(String::as_str) == Some("CREATE") {
        let sig: Vec<&Token> = fichas
            .iter()
            .filter(|f| !matches!(f, Token::Whitespace(_) | Token::SemiColon))
            .collect();
        let invisivel = matches!(sig.last(), Some(Token::Word(w)) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case("INVISIBLE"))
            && sig.iter().any(|f| matches!(f, Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case("INDEX")));
        // Busca em ASCII (o to_uppercase muda o tamanho de alguns caracteres)
        let posicao = texto
            .as_bytes()
            .windows("INVISIBLE".len())
            .rposition(|w| w.eq_ignore_ascii_case(b"INVISIBLE"));
        match posicao {
            Some(i) if invisivel => {
                sem_invisivel = format!("{}{}", &texto[..i], &texto[i + "INVISIBLE".len()..]);
                sem_invisivel.as_str()
            }
            _ => texto,
        }
    } else {
        texto
    };
    let sem_tipo;
    let texto = if d == Dialeto::Mysql
        && palavras.len() == 3
        && palavras[0] == "CREATE"
        && (palavras[1] == "FULLTEXT" || palavras[1] == "SPATIAL")
        && palavras[2] == "INDEX"
    {
        let i = texto.to_uppercase().find(&palavras[1]).unwrap_or(0);
        sem_tipo = format!("{}{}", &texto[..i], &texto[i + palavras[1].len()..]);
        sem_tipo.as_str()
    } else {
        texto
    };
    // O que o parser não lê e o DDL gera: o `SET NULL (b)` da FK (só nomes dentro) sai para a
    // leitura; o `PARTITION BY` do MySQL é conferido à parte, pela regra dele
    let sem_extras;
    let texto = match sem_clausulas_extras(&fichas, d)? {
        Some(t) => {
            sem_extras = t;
            sem_extras.as_str()
        }
        None => texto,
    };
    let comandos = Parser::parse_sql(dia.as_ref(), texto).map_err(|e| e.to_string())?;
    match comandos.as_slice() {
        [s] if comando_permitido(s, texto) => Ok(()),
        [_] => Err("comando fora dos que o DDL gera".into()),
        v => Err(format!("{} comandos onde devia haver um", v.len())),
    }
}

// Os comandos do Postgres que o parser não lê, pela forma exata (palavra por palavra):
// - `ALTER TABLE ONLY nome ALTER COLUMN campo SET STORAGE|COMPRESSION valor`
// - `COMMENT ON CONSTRAINT nome ON tabela IS 'texto'`
fn forma_postgres(fichas: &[Token]) -> bool {
    let sig: Vec<&Token> = fichas
        .iter()
        .filter(|f| !matches!(f, Token::Whitespace(_)))
        .collect();
    let mut k = 0;
    let palavra = |k: &mut usize, p: &str| -> bool {
        let ok = matches!(sig.get(*k), Some(Token::Word(w)) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(p));
        if ok {
            *k += 1;
        }
        ok
    };
    // Um nome: ident ou ident.ident
    let nome = |k: &mut usize| -> bool {
        if !matches!(sig.get(*k), Some(Token::Word(_))) {
            return false;
        }
        *k += 1;
        if matches!(sig.get(*k), Some(Token::Period)) {
            *k += 1;
            if !matches!(sig.get(*k), Some(Token::Word(_))) {
                return false;
            }
            *k += 1;
        }
        true
    };
    let fim = |k: usize| sig.len() == k || (sig.len() == k + 1 && sig[k] == &Token::SemiColon);
    if palavra(&mut k, "ALTER") {
        if !(palavra(&mut k, "TABLE")
            && palavra(&mut k, "ONLY")
            && nome(&mut k)
            && palavra(&mut k, "ALTER")
            && palavra(&mut k, "COLUMN")
            && matches!(sig.get(k), Some(Token::Word(_))))
        {
            return false;
        }
        k += 1;
        if !palavra(&mut k, "SET") {
            return false;
        }
        let valido = if palavra(&mut k, "STORAGE") {
            ["PLAIN", "EXTERNAL", "EXTENDED", "MAIN"]
                .iter()
                .any(|v| palavra(&mut k, v))
        } else if palavra(&mut k, "COMPRESSION") {
            ["pglz", "lz4"].iter().any(|v| palavra(&mut k, v))
        } else {
            false
        };
        return valido && fim(k);
    }
    if palavra(&mut k, "COMMENT") {
        let ok = palavra(&mut k, "ON")
            && palavra(&mut k, "CONSTRAINT")
            && matches!(sig.get(k), Some(Token::Word(_)));
        if !ok {
            return false;
        }
        k += 1;
        if !(palavra(&mut k, "ON") && nome(&mut k) && palavra(&mut k, "IS")) {
            return false;
        }
        if !matches!(sig.get(k), Some(Token::SingleQuotedString(_))) {
            return false;
        }
        return fim(k + 1);
    }
    false
}

// O comando sem o `(campos)` do `ON DELETE SET NULL (b)` e sem o `PARTITION BY` do MySQL (que
// passa pelo [`particao_mysql`]); None quando não tem nenhum dos dois
fn sem_clausulas_extras(fichas: &[Token], d: Dialeto) -> Result<Option<String>, String> {
    let sig: Vec<usize> = (0..fichas.len())
        .filter(|&i| !matches!(fichas[i], Token::Whitespace(_)))
        .collect();
    let palavra = |k: usize, p: &str| {
        sig.get(k)
            .is_some_and(|&i| matches!(&fichas[i], Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(p)))
    };
    let mut cortar: Vec<(usize, usize)> = Vec::new();
    let mut profundidade = 0i32;
    for k in 0..sig.len() {
        match fichas[sig[k]] {
            Token::LParen => profundidade += 1,
            Token::RParen => profundidade -= 1,
            _ => {}
        }
        // MySQL: `UNIQUE KEY x (c) INVISIBLE` dentro do CREATE TABLE (o parser não lê o
        // INVISIBLE do índice): sai para a leitura
        if d == Dialeto::Mysql
            && profundidade == 1
            && palavra(k, "INVISIBLE")
            && k > 0
            && fichas[sig[k - 1]] == Token::RParen
            && sig
                .get(k + 1)
                .is_some_and(|&i| matches!(fichas[i], Token::Comma | Token::RParen))
        {
            cortar.push((sig[k], sig[k] + 1));
        }
        // ON DELETE SET NULL|DEFAULT ( nome, nome )
        if palavra(k, "ON")
            && palavra(k + 1, "DELETE")
            && palavra(k + 2, "SET")
            && (palavra(k + 3, "NULL") || palavra(k + 3, "DEFAULT"))
            && sig.get(k + 4).is_some_and(|&i| fichas[i] == Token::LParen)
        {
            let mut j = k + 5;
            let mut nomes = 0;
            loop {
                match sig.get(j).map(|&i| &fichas[i]) {
                    Some(Token::Word(_)) => nomes += 1,
                    Some(Token::Comma) => {}
                    Some(Token::RParen) if nomes > 0 => break,
                    _ => return Err("ON DELETE SET (...) só com nomes de campo".into()),
                }
                j += 1;
            }
            cortar.push((sig[k + 4], sig[j] + 1));
        }
        if d == Dialeto::Mysql
            && profundidade == 0
            && palavra(k, "PARTITION")
            && palavra(k + 1, "BY")
        {
            let resto: String = fichas[sig[k]..]
                .iter()
                .map(|f| ficha_em_texto(f, d))
                .collect();
            particao_mysql(
                resto.trim_end_matches(|c: char| c == ';' || c.is_whitespace()),
                None,
            )?;
            cortar.push((sig[k], fichas.len()));
            break;
        }
    }
    if cortar.is_empty() {
        return Ok(None);
    }
    let mut saida = String::new();
    let mut i = 0;
    for (a, b) in cortar {
        saida.extend(fichas[i..a].iter().map(|f| ficha_em_texto(f, d)));
        i = b;
    }
    saida.extend(fichas[i..].iter().map(|f| ficha_em_texto(f, d)));
    Ok(Some(saida))
}

/// As funções que o MySQL aceita no particionamento.
const FUNCOES_PARTICAO: &[&str] = &[
    "year",
    "to_days",
    "to_seconds",
    "unix_timestamp",
    "month",
    "dayofmonth",
    "dayofweek",
    "dayofyear",
    "weekday",
    "quarter",
    "hour",
    "minute",
    "second",
    "microsecond",
    "abs",
    "ceiling",
    "floor",
    "mod",
    "datediff",
    "extract",
    "yearweek",
    "day",
];

/// O `PARTITION BY` do MySQL, conferido e reescrito: `RANGE|LIST [COLUMNS] (expr)` com as
/// partições (`VALUES LESS THAN (...)`, `VALUES IN (...)`), ou `HASH (expr)` / `KEY (campos)`
/// com `PARTITIONS n`. Nas expressões só campos (os da tabela, quando dados), números e as
/// funções de partição; nos valores só literais e MAXVALUE.
pub fn particao_mysql(texto: &str, campos: Option<&[String]>) -> Result<String, String> {
    let fichas: Vec<Token> = Tokenizer::new(&MySqlDialect {}, texto)
        .tokenize()
        .map_err(|e| e.message)?
        .into_iter()
        .filter(|f| !matches!(f, Token::Whitespace(_)))
        .collect();
    let mut p = 0usize;
    let erro = |o_que: &str| Err::<String, String>(format!("particionamento: {o_que}"));
    let eh = |p: usize, s: &str| matches!(fichas.get(p), Some(Token::Word(w)) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(s));
    let nome = |f: Option<&Token>| match f {
        Some(Token::Word(w)) => Some(w.value.clone()),
        _ => None,
    };
    if !(eh(0, "PARTITION") && eh(1, "BY")) {
        return erro("tem de começar com PARTITION BY");
    }
    p += 2;
    let mut saida = String::from("PARTITION BY ");
    if eh(p, "LINEAR") {
        saida.push_str("LINEAR ");
        p += 1;
    }
    // A expressão entre parênteses (os campos e as funções de partição)
    let expressao = |p: &mut usize| -> Result<String, String> {
        if fichas.get(*p) != Some(&Token::LParen) {
            return Err("falta o ( da expressão".into());
        }
        let mut prof = 0;
        let mut out = String::new();
        loop {
            let f = fichas.get(*p).ok_or("expressão sem fim")?;
            match f {
                Token::LParen => prof += 1,
                Token::RParen => prof -= 1,
                Token::Word(w) => {
                    let funcao = fichas.get(*p + 1) == Some(&Token::LParen);
                    let v = w.value.to_lowercase();
                    if funcao {
                        if w.quote_style.is_some() || !FUNCOES_PARTICAO.contains(&v.as_str()) {
                            return Err(format!(
                                "a função {} não vale no particionamento",
                                w.value
                            ));
                        }
                    } else if let Some(c) = campos {
                        if !c.iter().any(|k| k.eq_ignore_ascii_case(&w.value))
                            && !matches!(v.as_str(), "year" | "month" | "day" | "from")
                        {
                            return Err(format!("{} não é campo da tabela", w.value));
                        }
                    }
                }
                Token::Number(..)
                | Token::Comma
                | Token::Plus
                | Token::Minus
                | Token::Mul
                | Token::Div
                | Token::Mod => {}
                outro => return Err(format!("{outro} não vale na expressão")),
            }
            out.push_str(&match f {
                Token::Word(w) if w.quote_style.is_some() => {
                    format!("`{}`", w.value.replace('`', "``"))
                }
                Token::Comma => ", ".into(),
                outro => ficha_em_texto(outro, Dialeto::Mysql),
            });
            *p += 1;
            if prof == 0 {
                return Ok(out);
            }
        }
    };
    // Os valores de uma partição: literais, MAXVALUE e NULL
    let valores = |p: &mut usize| -> Result<String, String> {
        if fichas.get(*p) != Some(&Token::LParen) {
            return Err("falta o ( dos valores".into());
        }
        *p += 1;
        let mut out = Vec::new();
        let mut sinal = "";
        loop {
            match fichas.get(*p) {
                Some(Token::Minus) => sinal = "-",
                Some(Token::Number(n, _)) => {
                    out.push(format!("{sinal}{n}"));
                    sinal = "";
                }
                Some(Token::SingleQuotedString(t)) => {
                    out.push(format!("'{}'", t.replace('\\', "\\\\").replace('\'', "''")))
                }
                Some(Token::Word(w))
                    if w.quote_style.is_none()
                        && (w.value.eq_ignore_ascii_case("MAXVALUE")
                            || w.value.eq_ignore_ascii_case("NULL")) =>
                {
                    out.push(w.value.to_uppercase())
                }
                Some(Token::Comma) => {}
                Some(Token::RParen) => {
                    *p += 1;
                    return Ok(format!("({})", out.join(", ")));
                }
                Some(outro) => return Err(format!("{outro} não vale nos valores da partição")),
                None => return Err("valores sem fim".into()),
            }
            *p += 1;
        }
    };
    if eh(p, "RANGE") || eh(p, "LIST") {
        let range = eh(p, "RANGE");
        saida.push_str(if range { "RANGE " } else { "LIST " });
        p += 1;
        if eh(p, "COLUMNS") {
            saida.push_str("COLUMNS ");
            p += 1;
        }
        saida.push_str(&expressao(&mut p)?);
        if fichas.get(p) != Some(&Token::LParen) {
            return erro("faltam as partições");
        }
        p += 1;
        let mut partes = Vec::new();
        loop {
            if !eh(p, "PARTITION") {
                return erro("esperava PARTITION");
            }
            let n = nome(fichas.get(p + 1)).ok_or("partição sem nome")?;
            p += 2;
            if !eh(p, "VALUES") {
                return erro("esperava VALUES");
            }
            p += 1;
            let limite = if range {
                if !(eh(p, "LESS") && eh(p + 1, "THAN")) {
                    return erro("esperava LESS THAN");
                }
                p += 2;
                if eh(p, "MAXVALUE") {
                    p += 1;
                    "LESS THAN MAXVALUE".to_string()
                } else {
                    format!("LESS THAN {}", valores(&mut p)?)
                }
            } else {
                if !eh(p, "IN") {
                    return erro("esperava IN");
                }
                p += 1;
                format!("IN {}", valores(&mut p)?)
            };
            partes.push(format!(
                "PARTITION `{}` VALUES {limite}",
                n.replace('`', "``")
            ));
            match fichas.get(p) {
                Some(Token::Comma) => p += 1,
                Some(Token::RParen) => {
                    p += 1;
                    break;
                }
                _ => return erro("esperava , ou )"),
            }
        }
        saida.push_str(&format!(" ({})", partes.join(", ")));
    } else if eh(p, "HASH") || eh(p, "KEY") {
        let hash = eh(p, "HASH");
        saida.push_str(if hash { "HASH " } else { "KEY " });
        p += 1;
        saida.push_str(&expressao(&mut p)?);
        if eh(p, "PARTITIONS") {
            match fichas.get(p + 1) {
                Some(Token::Number(n, _)) if n.chars().all(|c| c.is_ascii_digit()) => {
                    saida.push_str(&format!(" PARTITIONS {n}"))
                }
                _ => return erro("PARTITIONS sem número"),
            }
            p += 2;
        }
    } else {
        return erro("só RANGE, LIST, HASH ou KEY");
    }
    if p != fichas.len() {
        return erro("sobrou texto depois das partições");
    }
    Ok(saida)
}

/// A chave de partição do Postgres (`RANGE (dt)`, `LIST (a, b)`, `HASH ((lower(x)))`),
/// conferida: só campos da tabela ou expressões imutáveis.
pub fn chave_particao(texto: &str, campos: &[String]) -> Result<String, String> {
    let t = texto.trim();
    let (metodo, _) = t
        .split_once(|c: char| c == ' ' || c == '(')
        .ok_or("chave de partição sem método")?;
    let metodo = metodo.to_uppercase();
    if !matches!(metodo.as_str(), "RANGE" | "LIST" | "HASH") {
        return Err(format!("método de partição {metodo} desconhecido"));
    }
    let resto = t[metodo.len()..].trim();
    let dentro = resto
        .strip_prefix('(')
        .and_then(|r| r.strip_suffix(')'))
        .ok_or("a chave de partição tem de vir entre parênteses")?;
    let mut itens = Vec::new();
    for item in dividir_virgulas(dentro) {
        let item = item.trim();
        if item.starts_with('(') {
            let e = expressao(item, Dialeto::Postgres, Uso::Campos(campos))?;
            imutavel_pg(&e)?;
            itens.push(format!("({e})"));
        } else {
            let e = expressao(item, Dialeto::Postgres, Uso::Campos(campos))?;
            if !campos
                .iter()
                .any(|c| super::ddl::ident(c, Dialeto::Postgres) == e)
            {
                return Err(format!("{item} não é campo da tabela"));
            }
            itens.push(e);
        }
    }
    if itens.is_empty() {
        return Err("chave de partição vazia".into());
    }
    Ok(format!("{metodo} ({})", itens.join(", ")))
}

/// Os limites de uma partição do Postgres (`FOR VALUES FROM ('2025-01-01') TO (...)`, `IN
/// (...)`, `WITH (MODULUS 4, REMAINDER 0)` ou `DEFAULT`), só com literais.
pub fn limites_particao(texto: &str) -> Result<String, String> {
    let fichas = Tokenizer::new(&PostgreSqlDialect {}, texto)
        .tokenize()
        .map_err(|e| e.message)?;
    let mut saida = String::new();
    for f in &fichas {
        match f {
            Token::Whitespace(_) => saida.push(' '),
            Token::Word(w)
                if w.quote_style.is_none()
                    && [
                        "FOR",
                        "VALUES",
                        "FROM",
                        "TO",
                        "IN",
                        "WITH",
                        "MODULUS",
                        "REMAINDER",
                        "MINVALUE",
                        "MAXVALUE",
                        "DEFAULT",
                        "TRUE",
                        "FALSE",
                        "NULL",
                    ]
                    .iter()
                    .any(|p| w.value.eq_ignore_ascii_case(p)) =>
            {
                saida.push_str(&w.value.to_uppercase())
            }
            Token::SingleQuotedString(t) => saida.push_str(&literal(t, Dialeto::Postgres)),
            Token::Number(n, _) => saida.push_str(n),
            Token::LParen | Token::RParen | Token::Comma | Token::Minus => {
                saida.push_str(&f.to_string())
            }
            outro => return Err(format!("{outro} não vale nos limites da partição")),
        }
    }
    let saida = saida.split_whitespace().collect::<Vec<_>>().join(" ");
    if !(saida.starts_with("FOR VALUES") || saida == "DEFAULT") {
        return Err("limites de partição têm de começar com FOR VALUES (ou ser DEFAULT)".into());
    }
    Ok(saida)
}

/// A restrição EXCLUDE do Postgres (`EXCLUDE USING gist (r WITH &&)`), conferida: método
/// conhecido, campos da tabela (ou expressões imutáveis), operadores só de símbolos e o
/// WHERE opcional também conferido.
pub fn exclusao(texto: &str, campos: &[String]) -> Result<String, String> {
    let t = texto.trim();
    let sem = t
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("EXCLUDE"))
        .map(|_| t[7..].trim())
        .ok_or("tem de começar com EXCLUDE")?;
    let (metodo, resto) = match sem.get(..5) {
        Some(p) if p.eq_ignore_ascii_case("USING") => {
            let r = sem[5..].trim();
            let fim = r
                .find(|c: char| c == '(' || c.is_whitespace())
                .ok_or("EXCLUDE sem elementos")?;
            (r[..fim].to_lowercase(), r[fim..].trim())
        }
        _ => ("btree".to_string(), sem),
    };
    if !matches!(
        metodo.as_str(),
        "gist" | "btree" | "hash" | "spgist" | "gin" | "brin"
    ) {
        return Err(format!("método {metodo} desconhecido"));
    }
    // Os elementos: até o parêntese que fecha o primeiro
    let mut prof = 0;
    let mut fim = None;
    let mut aspas = None;
    for (i, c) in resto.char_indices() {
        match aspas {
            Some(a) if c == a => aspas = None,
            Some(_) => {}
            None => match c {
                '\'' | '"' => aspas = Some(c),
                '(' => prof += 1,
                ')' => {
                    prof -= 1;
                    if prof == 0 {
                        fim = Some(i);
                        break;
                    }
                }
                _ => {}
            },
        }
    }
    let fim = fim.ok_or("EXCLUDE sem o ) dos elementos")?;
    if !resto.starts_with('(') {
        return Err("EXCLUDE sem os elementos entre parênteses".into());
    }
    let elementos = &resto[1..fim];
    let depois = resto[fim + 1..].trim();
    let mut saida = Vec::new();
    for elemento in dividir_virgulas(elementos) {
        let e = elemento.trim();
        let pos = e
            .to_uppercase()
            .rfind(" WITH ")
            .ok_or("cada elemento do EXCLUDE precisa de WITH operador")?;
        let (alvo, op) = (e[..pos].trim(), e[pos + 6..].trim());
        if op.is_empty() || !op.chars().all(|c| "&|<>=!@#~-+*/%^?".contains(c)) {
            return Err(format!("o operador {op} não vale (só símbolos)"));
        }
        let alvo = if alvo.starts_with('(') {
            let x = expressao(alvo, Dialeto::Postgres, Uso::Campos(campos))?;
            imutavel_pg(&x)?;
            format!("({x})")
        } else {
            // campo [opclass]
            let mut p = alvo.rsplitn(2, ' ');
            let ultimo = p.next().unwrap_or("");
            let (campo, classe) = match p.next() {
                Some(c)
                    if ultimo
                        .chars()
                        .all(|k| k.is_ascii_alphanumeric() || k == '_') =>
                {
                    (c.trim(), Some(ultimo))
                }
                _ => (alvo, None),
            };
            let x = expressao(campo, Dialeto::Postgres, Uso::Campos(campos))?;
            if !campos
                .iter()
                .any(|c| super::ddl::ident(c, Dialeto::Postgres) == x)
            {
                return Err(format!("{campo} não é campo da tabela"));
            }
            match classe {
                Some(k) => format!("{x} {k}"),
                None => x,
            }
        };
        saida.push(format!("{alvo} WITH {op}"));
    }
    if saida.is_empty() {
        return Err("EXCLUDE sem elementos".into());
    }
    let mut def = format!("EXCLUDE USING {metodo} ({})", saida.join(", "));
    if !depois.is_empty() {
        let w = depois
            .get(..5)
            .filter(|p| p.eq_ignore_ascii_case("WHERE"))
            .map(|_| depois[5..].trim())
            .ok_or("depois dos elementos só WHERE")?;
        let x = expressao(w, Dialeto::Postgres, Uso::Campos(campos))?;
        imutavel_pg(&x)?;
        def.push_str(&format!(" WHERE ({x})"));
    }
    Ok(def)
}

// Divide nas vírgulas de fora de parênteses e aspas
fn dividir_virgulas(texto: &str) -> Vec<String> {
    let mut partes = vec![String::new()];
    let mut prof = 0;
    let mut aspas: Option<char> = None;
    for c in texto.chars() {
        match aspas {
            Some(a) => {
                if c == a {
                    aspas = None;
                }
            }
            None => match c {
                '\'' | '"' => aspas = Some(c),
                '(' => prof += 1,
                ')' => prof -= 1,
                ',' if prof == 0 => {
                    partes.push(String::new());
                    continue;
                }
                _ => {}
            },
        }
        partes.last_mut().unwrap().push(c);
    }
    partes
        .into_iter()
        .filter(|p| !p.trim().is_empty())
        .collect()
}

/// Divide o script nos comandos (nos `;` de fora de aspas e comentários), cada um com o seu
/// `;`, pelas regras do PostgreSQL. As linhas de comentário entre eles ficam de fora.
pub fn dividir(script: &str) -> Vec<(usize, usize)> {
    dividir_em(script, Dialeto::Postgres)
}

/// Divide o script nos comandos pelo tokenizador do dialeto (o `E'\''` do Postgres e a `\'`
/// do MySQL ficam dentro do texto). Se o tokenizador não ler o script, divide à mão.
pub fn dividir_em(script: &str, d: Dialeto) -> Vec<(usize, usize)> {
    let dia = dialeto(d);
    let Ok(fichas) = Tokenizer::new(dia.as_ref(), script).tokenize_with_location() else {
        return dividir_a_mao(script);
    };
    // Linha e coluna (em caracteres, a partir de 1) para o byte no texto
    let inicios: Vec<usize> = std::iter::once(0)
        .chain(script.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    let byte = |linha: u64, coluna: u64| -> usize {
        let Some(&ini) = inicios.get(linha.saturating_sub(1) as usize) else {
            return script.len();
        };
        script[ini..]
            .char_indices()
            .nth(coluna.saturating_sub(1) as usize)
            .map_or(script.len(), |(i, _)| ini + i)
    };
    let mut saida = Vec::new();
    let mut inicio: Option<usize> = None;
    for f in &fichas {
        match &f.token {
            Token::Whitespace(
                Whitespace::Space
                | Whitespace::Tab
                | Whitespace::Newline
                | Whitespace::SingleLineComment { .. },
            ) => {}
            Token::SemiColon => {
                if let Some(s) = inicio.take() {
                    saida.push((s, byte(f.span.end.line, f.span.end.column)));
                }
            }
            _ => {
                inicio.get_or_insert_with(|| byte(f.span.start.line, f.span.start.column));
            }
        }
    }
    if let Some(s) = inicio {
        saida.push((s, script.len()));
    }
    saida
}

// A divisão à mão (aspas dobradas, comentários), para o que o tokenizador não lê
fn dividir_a_mao(script: &str) -> Vec<(usize, usize)> {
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
/// O que muda com o tempo (ou depende do catálogo): não entra em índice.
const VOLATEIS: &[&str] = &[
    "now",
    "current_timestamp",
    "current_date",
    "current_time",
    "localtimestamp",
    "localtime",
    "statement_timestamp",
    "clock_timestamp",
    "transaction_timestamp",
    "random",
    "gen_random_uuid",
    "uuid",
    "nextval",
    "regclass",
    "sysdate",
    "curdate",
    "curtime",
    "utc_timestamp",
];

/// Se a definição do índice é só um índice comum pelos campos (btree, sem WHERE, INCLUDE,
/// WITH, classe de operador, COLLATE ou NULLS NOT DISTINCT): aí os campos dizem tudo.
pub fn indice_simples(definicao: &str) -> bool {
    use sqlparser::ast::IndexType;
    let texto = definicao.trim().trim_end_matches(';');
    let Ok(v) = Parser::parse_sql(&PostgreSqlDialect {}, texto) else {
        return false;
    };
    let [Statement::CreateIndex(ci)] = v.as_slice() else {
        return false;
    };
    matches!(ci.using, None | Some(IndexType::BTree))
        && ci.include.is_empty()
        && ci.predicate.is_none()
        && ci.with.is_empty()
        && ci.nulls_distinct.is_none()
        && ci.columns.iter().all(|c| {
            c.operator_class.is_none()
                && matches!(c.column.expr, Expr::Identifier(_))
                && c.column.options.sort.is_none()
                && c.column.options.nulls_first.is_none()
        })
}

/// Um índice do MySQL lido do catálogo ou do .sql (`CREATE [UNIQUE|FULLTEXT|SPATIAL] INDEX n
/// ON t (campo, campo(10), (expr))`), reescrito pelos pedaços: preso à tabela dona, cada
/// campo da tabela e cada expressão conferida.
pub fn indice_mysql(
    definicao: &str,
    dono: &str,
    destino: &str,
    nome: &str,
    campos: &[String],
) -> Result<String, String> {
    let texto = definicao.trim().trim_end_matches(';');
    let fichas: Vec<Token> = Tokenizer::new(&MySqlDialect {}, texto)
        .tokenize()
        .map_err(|e| format!("não é SQL válido ({})", e.message))?
        .into_iter()
        .filter(|f| {
            !matches!(
                f,
                Token::Whitespace(Whitespace::Space | Whitespace::Tab | Whitespace::Newline)
            )
        })
        // O nome entre aspas duplas (do .sql importado) é o mesmo que entre crases
        .map(|f| match f {
            Token::DoubleQuotedString(t) => Token::make_word(&t, Some('`')),
            outro => outro,
        })
        .collect();
    if fichas
        .iter()
        .any(|f| matches!(f, Token::SemiColon | Token::Whitespace(_)))
    {
        return Err("tem ; ou comentário".into());
    }
    let palavra = |i: usize| match fichas.get(i) {
        Some(Token::Word(w)) if w.quote_style.is_none() => w.value.to_uppercase(),
        _ => String::new(),
    };
    let mut i = 0;
    if palavra(i) != "CREATE" {
        return Err("não é um CREATE INDEX do MySQL".into());
    }
    i += 1;
    let tipo = match palavra(i).as_str() {
        k @ ("UNIQUE" | "FULLTEXT" | "SPATIAL") => {
            i += 1;
            format!("{k} ")
        }
        _ => String::new(),
    };
    if palavra(i) != "INDEX" {
        return Err("não é um CREATE INDEX do MySQL".into());
    }
    i += 2; // INDEX nome (o nome sai do diagrama)
    if palavra(i) != "ON" {
        return Err("não é um CREATE INDEX do MySQL".into());
    }
    i += 1;
    // A tabela: [schema.]nome, e tem de ser a dona
    let mut tabela = String::new();
    while let Some(Token::Word(w)) = fichas.get(i) {
        tabela = w.value.clone();
        i += 1;
        if fichas.get(i) == Some(&Token::Period) {
            i += 1;
        } else {
            break;
        }
    }
    if !tabela.eq_ignore_ascii_case(dono) {
        return Err(format!(
            "o índice é de outra tabela ({tabela}), não de {dono}"
        ));
    }
    if fichas.get(i) != Some(&Token::LParen) || fichas.last() != Some(&Token::RParen) {
        return Err("a lista de campos do índice está mal escrita".into());
    }
    let corpo = &fichas[i + 1..fichas.len() - 1];
    // Os itens separados nas vírgulas de fora dos parênteses
    let mut itens: Vec<&[Token]> = Vec::new();
    let (mut nivel, mut ini) = (0, 0);
    for (j, f) in corpo.iter().enumerate() {
        match f {
            Token::LParen => nivel += 1,
            Token::RParen => nivel -= 1,
            Token::Comma if nivel == 0 => {
                itens.push(&corpo[ini..j]);
                ini = j + 1;
            }
            _ => {}
        }
    }
    itens.push(&corpo[ini..]);
    let mut saida = Vec::new();
    for item in itens {
        let (item, ordem) = match item.last() {
            Some(Token::Word(w))
                if w.quote_style.is_none()
                    && ["ASC", "DESC"].contains(&w.value.to_uppercase().as_str()) =>
            {
                (
                    &item[..item.len() - 1],
                    format!(" {}", w.value.to_uppercase()),
                )
            }
            _ => (item, String::new()),
        };
        let texto = match item {
            [Token::Word(w)] => {
                let c = campos
                    .iter()
                    .find(|c| c.eq_ignore_ascii_case(&w.value))
                    .ok_or_else(|| format!("o campo {} não é desta tabela", w.value))?;
                crate::modulos::banco::ddl::ident(c, Dialeto::Mysql)
            }
            [
                Token::Word(w),
                Token::LParen,
                Token::Number(n, _),
                Token::RParen,
            ] => {
                let c = campos
                    .iter()
                    .find(|c| c.eq_ignore_ascii_case(&w.value))
                    .ok_or_else(|| format!("o campo {} não é desta tabela", w.value))?;
                let n: u32 = n
                    .parse()
                    .map_err(|_| "prefixo do índice estranho".to_string())?;
                format!(
                    "{}({n})",
                    crate::modulos::banco::ddl::ident(c, Dialeto::Mysql)
                )
            }
            [Token::LParen, meio @ .., Token::RParen] => {
                let e: String = meio
                    .iter()
                    .map(|t| ficha_em_texto(t, Dialeto::Mysql))
                    .collect::<Vec<_>>()
                    .join(" ");
                if meio.iter().any(|t| matches!(t, Token::Word(w) if w.quote_style.is_none() && VOLATEIS.contains(&w.value.to_lowercase().as_str()))) {
                    return Err("expressão que muda com o tempo não vale em índice".into());
                }
                format!("({})", expressao(&e, Dialeto::Mysql, Uso::Campos(campos))?)
            }
            _ => return Err("item do índice mal escrito".into()),
        };
        saida.push(format!("{texto}{ordem}"));
    }
    Ok(format!(
        "CREATE {tipo}INDEX {nome} ON {destino} ({});",
        saida.join(", ")
    ))
}

/// O índice do MySQL escrito para o Postgres (crase vira aspas duplas), ou por que não dá:
/// o FULLTEXT e o prefixo (`campo(10)`) não existem lá.
pub fn indice_mysql_para_pg(definicao: &str) -> Result<String, String> {
    let fichas = Tokenizer::new(&MySqlDialect {}, definicao)
        .tokenize()
        .map_err(|e| format!("não é SQL válido ({})", e.message))?;
    let palavras: Vec<String> = fichas
        .iter()
        .filter_map(|f| match f {
            Token::Word(w) if w.quote_style.is_none() => Some(w.value.to_uppercase()),
            _ => None,
        })
        .collect();
    if palavras.iter().any(|w| w == "FULLTEXT" || w == "SPATIAL") {
        return Err("o FULLTEXT/SPATIAL do MySQL não tem igual no Postgres (lá seria um GIN sobre to_tsvector)".into());
    }
    let sem_espaco: Vec<&Token> = fichas
        .iter()
        .filter(|f| !matches!(f, Token::Whitespace(_)))
        .collect();
    if sem_espaco.windows(4).any(|w| matches!(w, [Token::Word(p), Token::LParen, Token::Number(..), Token::RParen] if p.quote_style.is_some() || !FUNCOES.contains(&p.value.to_lowercase().as_str()))) {
        return Err("o prefixo do MySQL (campo(n)) não existe no Postgres".into());
    }
    Ok(fichas
        .into_iter()
        .map(|f| match f {
            Token::Word(w) if w.quote_style == Some('`') => {
                format!("\"{}\"", w.value.replace('"', "\"\""))
            }
            outro => ficha_em_texto(&outro, Dialeto::Postgres),
        })
        .collect())
}

/// Por que um índice do Postgres não vai inteiro para o MySQL (para o aviso).
pub fn por_que_nao_mysql(definicao: &str) -> String {
    use sqlparser::ast::IndexType;
    let Ok(v) = Parser::parse_sql(
        &PostgreSqlDialect {},
        definicao.trim().trim_end_matches(';'),
    ) else {
        return "a definição não foi entendida".into();
    };
    let [Statement::CreateIndex(ci)] = v.as_slice() else {
        return "a definição não foi entendida".into();
    };
    let mut motivos = Vec::new();
    if let Some(u) = ci.using.as_ref().filter(|u| !matches!(u, IndexType::BTree)) {
        motivos.push(format!("USING {u}"));
    }
    if ci.predicate.is_some() {
        motivos.push("WHERE (índice parcial)".to_string());
    }
    if !ci.include.is_empty() {
        motivos.push("INCLUDE".to_string());
    }
    if ci.nulls_distinct == Some(false) {
        motivos.push("NULLS NOT DISTINCT".to_string());
    }
    if !ci.with.is_empty() {
        motivos.push("WITH (…)".to_string());
    }
    if ci.columns.iter().any(|c| c.operator_class.is_some()) {
        motivos.push("classe de operador".to_string());
    }
    if ci
        .columns
        .iter()
        .any(|c| matches!(c.column.expr, Expr::Collate { .. }))
    {
        motivos.push("COLLATE".to_string());
    }
    // O MySQL 8.0.13+ tem índice funcional: o que falta é a tradução da expressão
    let expressao = ci
        .columns
        .iter()
        .any(|c| !matches!(c.column.expr, Expr::Identifier(_) | Expr::Collate { .. }));
    let sem_traducao = "a expressão não tem tradução segura para o índice funcional do MySQL 8 (usa função ou operador que lá não existe, ou um campo TEXT, que o MySQL não indexa por expressão)";
    match (motivos.is_empty(), expressao) {
        (true, true) => sem_traducao.into(),
        (true, false) => "a definição não foi entendida".into(),
        (false, true) => format!("o MySQL não tem {}; e {sem_traducao}", motivos.join(", ")),
        (false, false) => format!("o MySQL não tem {}", motivos.join(", ")),
    }
}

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
    // Índice só aceita o que não muda com o tempo (o Postgres exige IMMUTABLE)
    if let Some(w) = fichas.iter().find_map(|f| match f {
        Token::Word(w)
            if w.quote_style.is_none() && VOLATEIS.contains(&w.value.to_lowercase().as_str()) =>
        {
            Some(w.value.clone())
        }
        _ => None,
    }) {
        return Err(format!("{w} muda com o tempo e não vale em índice"));
    }
    // E'…' e U&'…' como nas outras expressões: o texto com escape não entra
    if fichas.iter().any(|f| {
        matches!(
            f,
            Token::EscapedStringLiteral(_) | Token::UnicodeStringLiteral(_)
        )
    }) {
        return Err("o símbolo E'…' ou U&'…' não vale aqui (use '…' com aspas dobradas)".into());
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
                    // O pg_get_indexdef escreve o número entre aspas (`fillfactor='70'`)
                    && (matches!(right.as_ref(), Expr::Value(v) if match &v.value {
                        Value::Number(..) | Value::Boolean(_) => true,
                        Value::SingleQuotedString(t) => !t.is_empty() && t.len() <= 20 && (t.chars().all(|c| c.is_ascii_digit()) || ["on", "off", "true", "false", "auto"].contains(&t.to_lowercase().as_str())),
                        _ => false,
                    })
                    || matches!(right.as_ref(), Expr::Identifier(i) if ["on", "off", "true", "false", "auto"].contains(&i.value.to_lowercase().as_str())))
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
    Ok(restaurar(format!("{};", Statement::CreateIndex(ci))))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // O Display do sqlparser não dobra a aspa que vem depois da barra: o texto sai por `literal`
    #[test]
    fn texto_com_barra_e_aspa_nao_fecha_a_aspa() {
        let pg = expressao("'\\''; drop table x; --'", Dialeto::Postgres, Uso::Padrao).unwrap();
        assert_eq!(pg, "'\\''; drop table x; --'");
        let my = expressao("'\\\\''; drop'", Dialeto::Mysql, Uso::Padrao).unwrap();
        assert_eq!(my, "'\\\\''; drop'");
        // O NUL do MySQL sai como \0, nunca o byte
        let nul = expressao("(a <> '\\0')", Dialeto::Mysql, Uso::Campos(&["a".into()])).unwrap();
        assert!(!nul.contains('\0') && nul.contains("\\0"), "{nul:?}");
        assert!(expressao("'a\u{E000}1\u{E001}'", Dialeto::Postgres, Uso::Padrao).is_err());
    }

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

#[cfg(test)]
mod testes_r13 {
    use super::*;

    #[test]
    fn unique_key_invisible_do_mysql_passa() {
        assert!(comando("CREATE TABLE `p` (\n    `id` INT,\n    `nome` VARCHAR(80),\n    PRIMARY KEY (`id`),\n    UNIQUE KEY `ux` (`nome`) INVISIBLE\n);", Dialeto::Mysql).is_ok());
    }

    // O bloco dos papéis passa como foi escrito; qualquer mudança nele é recusada
    #[test]
    fn bloco_dos_papeis_so_na_forma_exata() {
        let b = com_papeis(
            "GRANT SELECT ON TABLE \"app\".\"t\" TO ",
            &["r1".into(), "x\"; drop".into()],
            " WITH GRANT OPTION",
        )
        .unwrap();
        assert!(comando(&b, Dialeto::Postgres).is_ok());
        assert_eq!(
            dividir_em(&format!("{b}\nSELECT 1;"), Dialeto::Postgres).len(),
            2
        );
        for ruim in [
            b.replace("EXECUTE", "EXECUTE 'DROP TABLE x' ||"),
            b.replace("'r1'", "'r1' || (SELECT 'x')"),
            b.replace("WITH GRANT OPTION'", "; DROP TABLE x'"),
        ] {
            assert!(comando(&ruim, Dialeto::Postgres).is_err(), "{ruim}");
        }
        assert!(
            com_papeis(
                "DROP TABLE x; GRANT SELECT ON TABLE t TO ",
                &["r".into()],
                ""
            )
            .is_err()
        );
        assert!(com_papeis("GRANT SELECT ON TABLE t TO ", &["$aurafetch$".into()], "").is_err());
    }
}

// O operador interno do catálogo do Postgres na forma SQL que o usuário escreveu
pub fn forma_do_usuario(op: &str) -> String {
    match op {
        "~~" => "LIKE",
        "!~~" => "NOT LIKE",
        "~~*" => "ILIKE",
        "!~~*" => "NOT ILIKE",
        "#>" => "#> (caminho JSON)",
        "#>>" => "#>> (caminho JSON como texto)",
        outro => outro,
    }
    .to_string()
}
