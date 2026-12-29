//! Tradução de expressões (CHECK, DEFAULT, coluna calculada) entre Postgres e MySQL pela
//! árvore do sqlparser. Cada construção tem uma regra explícita por par de dialetos; o que
//! não está na tabela é recusado com o motivo (nunca copiado cru).

use crate::modulos::banco::ddl::Dialeto;
use crate::modulos::banco::modelo::Tabela;
use crate::modulos::banco::seguro;
use sqlparser::ast::{
    BinaryOperator, CastKind, DataType, Expr, Function, FunctionArg, FunctionArgExpr,
    FunctionArguments, Ident, InTarget, UnaryOperator, Value,
};
use sqlparser::dialect::{MySqlDialect, PostgreSqlDialect};
use sqlparser::parser::Parser;

// #region Entrada
/// Onde a expressão vai: o CHECK do MySQL precisa ser booleano de verdade.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Uso {
    Check,
    Padrao,
    Calculada,
}

/// A expressão (na forma guardada no diagrama: nomes entre aspas duplas e texto padrão) do
/// dialeto `de` escrita para o dialeto `para`, ou por que não dá.
pub fn traduzir(
    expressao: &str,
    de: Dialeto,
    para: Dialeto,
    tabela: &Tabela,
    uso: Uso,
) -> Result<String, String> {
    let texto = match de {
        // O MySQL lê "x" como texto: os nomes vão para crase e a barra do texto, dobrada
        Dialeto::Mysql => para_mysql_cru(expressao),
        Dialeto::Postgres => expressao.to_string(),
    };
    let arvore = match de {
        Dialeto::Mysql => Parser::new(&MySqlDialect {}).try_with_sql(&texto),
        Dialeto::Postgres => Parser::new(&PostgreSqlDialect {}).try_with_sql(&texto),
    }
    .and_then(|mut p| p.parse_expr())
    .map_err(|e| format!("a expressão não foi entendida ({e})"))?;
    let t = Tradutor { de, para, tabela };
    // Calculada booleana: o Postgres guarda true/false e o MySQL 1/0 (no texto, 't' ≠ '1')
    if uso == Uso::Calculada && de != para && t.booleano(&arvore) {
        return Err("é uma condição (verdadeiro/falso), que cada banco guarda de um jeito".into());
    }
    let mut saida = t.expr(&arvore)?;
    // O CHECK do MySQL recusa o que não é booleano (erro 3812): o CASE vira comparação
    // (o CASE, mesmo com resultados booleanos, o MySQL não aceita direto)
    if uso == Uso::Check
        && para == Dialeto::Mysql
        && de != para
        && (!t.booleano(&arvore) || eh_case(&arvore))
    {
        saida = format!("({saida}) <> 0");
    }
    Ok(saida)
}

// "x" → `x` e a barra do texto dobrada (a forma guardada é a do SQL padrão)
fn para_mysql_cru(expr: &str) -> String {
    let mut saida = String::new();
    let mut texto = false;
    let mut nome = false;
    let mut chars = expr.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' if !nome => {
                texto = !texto;
                saida.push(c);
            }
            '\\' if texto => saida.push_str("\\\\"),
            '"' if !texto && nome && chars.peek() == Some(&'"') => {
                chars.next();
                saida.push('"');
            }
            '"' if !texto => {
                nome = !nome;
                saida.push('`');
            }
            '`' if nome => saida.push_str("``"),
            _ => saida.push(c),
        }
    }
    saida
}
// #endregion

// #region Tradutor
struct Tradutor<'a> {
    de: Dialeto,
    para: Dialeto,
    tabela: &'a Tabela,
}

fn nao(o_que: &str, para: Dialeto) -> String {
    format!(
        "{o_que} não tem tradução para o {}",
        match para {
            Dialeto::Mysql => "MySQL",
            Dialeto::Postgres => "Postgres",
        }
    )
}

impl Tradutor<'_> {
    fn mesmo(&self) -> bool {
        self.de == self.para
    }

    // O nome do campo como o destino escreve: o nome de verdade da tabela (a caixa do
    // Postgres sem aspas é minúscula), sempre entre aspas/crases
    fn nome(&self, i: &Ident) -> String {
        let lido = if self.de == Dialeto::Postgres && i.quote_style.is_none() {
            i.value.to_lowercase()
        } else {
            i.value.clone()
        };
        let real = self
            .tabela
            .colunas
            .iter()
            .find(|c| c.nome == lido)
            .or_else(|| {
                (self.de == Dialeto::Mysql)
                    .then(|| {
                        self.tabela
                            .colunas
                            .iter()
                            .find(|c| c.nome.eq_ignore_ascii_case(&lido))
                    })
                    .flatten()
            })
            .map(|c| c.nome.clone())
            .unwrap_or(lido);
        match self.para {
            Dialeto::Mysql => format!("`{}`", real.replace('`', "``")),
            Dialeto::Postgres => format!("\"{}\"", real.replace('"', "\"\"")),
        }
    }

    fn texto(&self, t: &str) -> Result<String, String> {
        if self.para == Dialeto::Postgres && t.contains('\0') {
            return Err("o Postgres não aceita o caractere NUL dentro do texto".into());
        }
        Ok(seguro::literal(t, self.para))
    }

    fn valor(&self, v: &Value) -> Result<String, String> {
        Ok(match v {
            Value::Number(n, _) => n.clone(),
            Value::SingleQuotedString(t)
            | Value::EscapedStringLiteral(t)
            | Value::NationalStringLiteral(t) => self.texto(t)?,
            // O "x" do MySQL é texto
            Value::DoubleQuotedString(t) if self.de == Dialeto::Mysql => self.texto(t)?,
            Value::Boolean(b) => if *b { "TRUE" } else { "FALSE" }.into(),
            Value::Null => "NULL".into(),
            Value::SingleQuotedByteStringLiteral(b) if b.chars().all(|c| c == '0' || c == '1') => {
                format!("B'{b}'")
            }
            Value::HexStringLiteral(h) if self.mesmo() => format!("X'{h}'"),
            outro => return Err(nao(&format!("o valor {outro}"), self.para)),
        })
    }

    // É uma expressão booleana (comparação, AND/OR, IS, IN, LIKE...)
    fn booleano(&self, e: &Expr) -> bool {
        match e {
            Expr::Nested(x) => self.booleano(x),
            Expr::BinaryOp { op, .. } => matches!(
                op,
                BinaryOperator::Eq
                    | BinaryOperator::NotEq
                    | BinaryOperator::Lt
                    | BinaryOperator::LtEq
                    | BinaryOperator::Gt
                    | BinaryOperator::GtEq
                    | BinaryOperator::And
                    | BinaryOperator::Or
                    | BinaryOperator::Spaceship
                    | BinaryOperator::PGRegexMatch
                    | BinaryOperator::PGRegexIMatch
                    | BinaryOperator::PGRegexNotMatch
                    | BinaryOperator::PGRegexNotIMatch
                    | BinaryOperator::PGLikeMatch
                    | BinaryOperator::PGILikeMatch
                    | BinaryOperator::PGNotLikeMatch
                    | BinaryOperator::PGNotILikeMatch
            ),
            Expr::UnaryOp {
                op: UnaryOperator::Not,
                ..
            } => true,
            Expr::IsNull(_)
            | Expr::IsNotNull(_)
            | Expr::IsTrue(_)
            | Expr::IsNotTrue(_)
            | Expr::IsFalse(_)
            | Expr::IsNotFalse(_)
            | Expr::IsDistinctFrom(..)
            | Expr::IsNotDistinctFrom(..)
            | Expr::In { .. }
            | Expr::Between { .. }
            | Expr::Like { .. }
            | Expr::ILike { .. }
            | Expr::SimilarTo { .. }
            | Expr::RLike { .. }
            | Expr::AnyOp { .. }
            | Expr::AllOp { .. } => true,
            Expr::Value(v) => matches!(v.value, Value::Boolean(_)),
            Expr::Case {
                conditions,
                else_result,
                ..
            } => {
                conditions.iter().any(|c| self.booleano(&c.result))
                    || else_result.as_ref().is_some_and(|x| self.booleano(x))
            }
            Expr::Function(f) => {
                let n = nome_funcao(f);
                n == "regexp_like"
                    || n == "if"
                        && {
                            let FunctionArguments::List(l) = &f.args else {
                                return false;
                            };
                            l.args.iter().skip(1).any(|a| {
                            matches!(a, FunctionArg::Unnamed(FunctionArgExpr::Expr(x)) if self.booleano(x))
                        })
                        }
            }
            _ => false,
        }
    }

    fn expr(&self, e: &Expr) -> Result<String, String> {
        let para = self.para;
        Ok(match e {
            Expr::Identifier(i) => self.nome(i),
            Expr::CompoundIdentifier(partes) => {
                // `tabela.campo`: o campo (a expressão é da própria tabela)
                let ultimo = partes.last().ok_or("nome vazio")?;
                self.nome(ultimo)
            }
            Expr::Value(v) => self.valor(&v.value)?,
            Expr::Nested(x) => format!("({})", self.expr(x)?),
            Expr::UnaryOp { op, expr } => match op {
                UnaryOperator::Not => format!("NOT {}", self.expr(expr)?),
                UnaryOperator::Minus => format!("-{}", self.expr(expr)?),
                UnaryOperator::Plus => format!("+{}", self.expr(expr)?),
                outro => {
                    return Err(nao(
                        &format!(
                            "o operador {}",
                            super::seguro::forma_do_usuario(&outro.to_string())
                        ),
                        para,
                    ));
                }
            },
            Expr::IsNull(x) => format!("{} IS NULL", self.expr(x)?),
            Expr::IsNotNull(x) => format!("{} IS NOT NULL", self.expr(x)?),
            Expr::IsTrue(x) => format!("{} IS TRUE", self.expr(x)?),
            Expr::IsNotTrue(x) => format!("{} IS NOT TRUE", self.expr(x)?),
            Expr::IsFalse(x) => format!("{} IS FALSE", self.expr(x)?),
            Expr::IsNotFalse(x) => format!("{} IS NOT FALSE", self.expr(x)?),
            Expr::IsDistinctFrom(a, b) => match para {
                Dialeto::Mysql => format!("NOT ({} <=> {})", self.expr(a)?, self.expr(b)?),
                Dialeto::Postgres => {
                    format!("{} IS DISTINCT FROM {}", self.expr(a)?, self.expr(b)?)
                }
            },
            Expr::IsNotDistinctFrom(a, b) => match para {
                Dialeto::Mysql => format!("({} <=> {})", self.expr(a)?, self.expr(b)?),
                Dialeto::Postgres => {
                    format!("{} IS NOT DISTINCT FROM {}", self.expr(a)?, self.expr(b)?)
                }
            },
            // MySQL (collation _ci) → Postgres: o IN de texto sem diferenciar caixa
            Expr::In {
                expr,
                target: InTarget::List(lista),
                negated,
                ..
            } if self.de == Dialeto::Mysql
                && para == Dialeto::Postgres
                && self.texto_ci(expr)
                && lista.iter().all(eh_texto) =>
            {
                format!(
                    "lower({}) {}IN ({})",
                    self.expr(expr)?,
                    if *negated { "NOT " } else { "" },
                    lista
                        .iter()
                        .map(|x| self.expr(x).map(|t| format!("lower({t})")))
                        .collect::<Result<Vec<_>, _>>()?
                        .join(", ")
                )
            }
            Expr::In {
                expr,
                target: InTarget::List(lista),
                negated,
                ..
            } => format!(
                "{} {}IN ({})",
                self.expr(expr)?,
                if *negated { "NOT " } else { "" },
                self.lista(lista)?
            ),
            Expr::Between {
                expr,
                negated,
                low,
                high,
            } => format!(
                "{} {}BETWEEN {} AND {}",
                self.expr(expr)?,
                if *negated { "NOT " } else { "" },
                self.expr(low)?,
                self.expr(high)?
            ),
            Expr::Like {
                negated,
                any: false,
                expr,
                pattern,
                escape_char,
            } => self.like(expr, pattern, escape_char.as_deref(), *negated, false)?,
            Expr::ILike {
                negated,
                any: false,
                expr,
                pattern,
                escape_char,
            } => self.like(expr, pattern, escape_char.as_deref(), *negated, true)?,
            // SIMILAR TO: só no Postgres
            Expr::SimilarTo {
                negated,
                expr,
                pattern,
                escape_char: None,
            } if self.mesmo() && para == Dialeto::Postgres => format!(
                "{} {}SIMILAR TO {}",
                self.expr(expr)?,
                if *negated { "NOT " } else { "" },
                self.expr(pattern)?
            ),
            Expr::SimilarTo { .. } => return Err(nao("o SIMILAR TO", para)),
            // REGEXP do MySQL: sem caixa na collation _ci (a padrão), com caixa na _bin/_cs
            Expr::RLike {
                negated,
                expr,
                pattern,
                ..
            } => self.regex(expr, pattern, None, *negated)?,
            Expr::BinaryOp { left, op, right } => self.binario(left, op, right)?,
            Expr::AnyOp {
                left,
                compare_op,
                right,
                ..
            } if *compare_op == BinaryOperator::Eq => {
                let itens = elementos(right).ok_or_else(|| nao("o = ANY sem lista", para))?;
                // O cast para texto do campo e dos textos (que o Postgres põe no IN) sai
                let itens: Vec<Expr> = itens.iter().map(|x| sem_cast_de_texto(x, true)).collect();
                format!(
                    "{} IN ({})",
                    self.expr(&{
                        let sem = sem_cast_de_texto(left, false);
                        // Só o campo que já é texto perde o cast (o número comparado com '01' mudaria)
                        match &sem {
                            Expr::Identifier(i) if self.campo_texto(&i.value) => sem,
                            _ => (**left).clone(),
                        }
                    })?,
                    self.lista(&itens)?
                )
            }
            Expr::AllOp {
                left,
                compare_op,
                right,
            } if *compare_op == BinaryOperator::NotEq => {
                let itens = elementos(right).ok_or_else(|| nao("o <> ALL sem lista", para))?;
                format!("{} NOT IN ({})", self.expr(left)?, self.lista(&itens)?)
            }
            Expr::Case {
                operand,
                conditions,
                else_result,
                ..
            } => self.caso(operand.as_deref(), conditions, else_result.as_deref())?,
            Expr::Cast {
                kind: CastKind::Cast | CastKind::DoubleColon,
                expr,
                data_type,
                format: None,
            } => self.cast(expr, data_type)?,
            Expr::Interval(iv) => self.intervalo(iv)?,
            Expr::TypedString(ts) => {
                let tipo = ts.data_type.to_string().to_uppercase();
                let v = match &ts.value.value {
                    Value::SingleQuotedString(t) => t.clone(),
                    outro => return Err(nao(&format!("o valor {outro}"), para)),
                };
                match tipo.as_str() {
                    "DATE" | "TIME" | "TIMESTAMP" => format!("{tipo} {}", self.texto(&v)?),
                    _ => return Err(nao(&format!("o literal {tipo}"), para)),
                }
            }
            Expr::Extract { field, expr, .. } => {
                let campo = field.to_string().to_uppercase();
                if !matches!(
                    campo.as_str(),
                    "YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND" | "QUARTER" | "WEEK"
                ) {
                    return Err(nao(&format!("o EXTRACT({campo})"), para));
                }
                format!("EXTRACT({campo} FROM {})", self.expr(expr)?)
            }
            Expr::Ceil { expr, .. } => format!("CEIL({})", self.expr(expr)?),
            Expr::Floor { expr, .. } => format!("FLOOR({})", self.expr(expr)?),
            Expr::Position { expr, r#in } => {
                format!("POSITION({} IN {})", self.expr(expr)?, self.expr(r#in)?)
            }
            Expr::Substring {
                expr,
                substring_from,
                substring_for,
                ..
            } => {
                let mut a = vec![self.expr(expr)?];
                if let Some(f) = substring_from {
                    a.push(self.expr(f)?);
                } else {
                    a.push("1".into());
                }
                if let Some(f) = substring_for {
                    a.push(self.expr(f)?);
                }
                format!("SUBSTRING({})", a.join(", "))
            }
            Expr::Trim {
                trim_where: None,
                trim_what: None,
                expr,
                trim_characters: None,
            } => format!("TRIM({})", self.expr(expr)?),
            Expr::Function(f) => self.funcao(f)?,
            Expr::Collate { expr, collation } if self.mesmo() => {
                format!("{} COLLATE {collation}", self.expr(expr)?)
            }
            outro => {
                let nome = format!("{outro}");
                let curto: String = nome.chars().take(40).collect();
                return Err(nao(&format!("a construção {curto}"), para));
            }
        })
    }

    fn lista(&self, itens: &[Expr]) -> Result<String, String> {
        Ok(itens
            .iter()
            .map(|x| self.expr(x))
            .collect::<Result<Vec<_>, _>>()?
            .join(", "))
    }

    fn binario(&self, l: &Expr, op: &BinaryOperator, r: &Expr) -> Result<String, String> {
        let para = self.para;
        use BinaryOperator as B;
        // O LIKE/ILIKE como o catálogo do Postgres o devolve (`~~`, `!~~*`)
        if matches!(
            op,
            B::PGLikeMatch | B::PGILikeMatch | B::PGNotLikeMatch | B::PGNotILikeMatch
        ) {
            return self.like(
                l,
                r,
                None,
                matches!(op, B::PGNotLikeMatch | B::PGNotILikeMatch),
                matches!(op, B::PGILikeMatch | B::PGNotILikeMatch),
            );
        }
        // MySQL (collation _ci) → Postgres: o = / <> de texto sem diferenciar caixa
        if self.de == Dialeto::Mysql
            && para == Dialeto::Postgres
            && matches!(op, B::Eq | B::NotEq)
            && (self.texto_ci(l) && (eh_texto(r) || self.texto_ci(r))
                || self.texto_ci(r) && eh_texto(l))
        {
            return Ok(format!(
                "lower({}) {} lower({})",
                self.expr(l)?,
                if *op == B::Eq { "=" } else { "<>" },
                self.expr(r)?
            ));
        }
        // Booleano comparado com 0/1 (o MySQL guarda booleano como número): no Postgres, a
        // própria condição
        if para == Dialeto::Postgres
            && !self.mesmo()
            && matches!(op, B::Eq | B::NotEq)
            && let Some(n) = zero_ou_um(r)
            && self.booleano(l)
        {
            let verdade = (n == 1) == (*op == B::Eq);
            let c = self.expr(l)?;
            return Ok(if verdade {
                format!("({c})")
            } else {
                format!("NOT ({c})")
            });
        }
        // Data ± número de dias (`CURRENT_DATE - 1`): no MySQL vira número; lá é INTERVAL
        if para == Dialeto::Mysql
            && self.de == Dialeto::Postgres
            && matches!(op, B::Plus | B::Minus)
            && eh_data(l, self.tabela)
            && let Some(n) = inteiro(r)
        {
            return Ok(format!(
                "{} {} INTERVAL {n} DAY",
                self.expr(l)?,
                if *op == B::Plus { "+" } else { "-" }
            ));
        }
        let (a, b) = (self.expr(l)?, self.expr(r)?);
        let simples = match op {
            B::Plus => "+",
            B::Minus => "-",
            B::Multiply => "*",
            B::Modulo => "%",
            B::Eq => "=",
            B::NotEq => "<>",
            B::Lt => "<",
            B::LtEq => "<=",
            B::Gt => ">",
            B::GtEq => ">=",
            B::And => "AND",
            B::Or => "OR",
            _ => "",
        };
        if !simples.is_empty() {
            return Ok(format!("{a} {simples} {b}"));
        }
        // A divisão: no Postgres inteiro / inteiro corta as casas (o DIV do MySQL); no MySQL o
        // `/` sempre dá decimal
        let inteira = matches!(op, B::Divide) && self.inteiro_tipado(l) && self.inteiro_tipado(r);
        Ok(match (op, self.de, para) {
            (B::Divide, Dialeto::Postgres, Dialeto::Mysql) if inteira => format!("{a} DIV {b}"),
            (B::Divide, d, p) if d == p => format!("{a} / {b}"),
            (B::Divide, Dialeto::Mysql, Dialeto::Postgres) => {
                format!("CAST({a} AS numeric) / {b}")
            }
            (B::Divide, Dialeto::Postgres, Dialeto::Mysql) => {
                return Err("tem divisão de decimais, que muda de escala (o MySQL arredonda pelo div_precision_increment); reescreva com cast".into());
            }
            (B::MyIntegerDivide, Dialeto::Mysql, Dialeto::Mysql) => format!("{a} DIV {b}"),
            // O DIV: entre inteiros, o `/` do Postgres faz igual (corta para o zero)
            (B::MyIntegerDivide, Dialeto::Mysql, Dialeto::Postgres)
                if self.inteiro_tipado(l) && self.inteiro_tipado(r) =>
            {
                format!("{a} / {b}")
            }
            (B::MyIntegerDivide, Dialeto::Mysql, Dialeto::Postgres) => {
                format!("trunc(CAST({a} AS numeric) / {b})")
            }
            (B::StringConcat, Dialeto::Postgres, Dialeto::Postgres) => format!("{a} || {b}"),
            (B::StringConcat, Dialeto::Postgres, Dialeto::Mysql) => format!("CONCAT({a}, {b})"),
            (B::Spaceship, _, Dialeto::Mysql) => format!("{a} <=> {b}"),
            (B::Spaceship, _, Dialeto::Postgres) => format!("{a} IS NOT DISTINCT FROM {b}"),
            (
                B::PGRegexMatch | B::PGRegexIMatch | B::PGRegexNotMatch | B::PGRegexNotIMatch,
                Dialeto::Postgres,
                Dialeto::Postgres,
            ) => format!("{a} {op} {b}"),
            (
                B::PGRegexMatch | B::PGRegexIMatch | B::PGRegexNotMatch | B::PGRegexNotIMatch,
                _,
                _,
            ) => {
                let sem_caixa = matches!(op, B::PGRegexIMatch | B::PGRegexNotIMatch);
                let negado = matches!(op, B::PGRegexNotMatch | B::PGRegexNotIMatch);
                format!(
                    "{}REGEXP_LIKE({a}, {b}, '{}')",
                    if negado { "NOT " } else { "" },
                    if sem_caixa { "i" } else { "c" }
                )
            }
            (B::Arrow | B::LongArrow, d, p) if d == p => format!("{a} {op} {b}"),
            // O ou exclusivo bit a bit: no mesmo banco; entre os dois o resultado muda (o do
            // MySQL é sem sinal), então fica de fora
            (B::BitwiseXor, Dialeto::Mysql, Dialeto::Mysql) => format!("{a} ^ {b}"),
            (B::PGBitwiseXor, Dialeto::Postgres, Dialeto::Postgres) => format!("{a} # {b}"),
            (B::BitwiseXor | B::PGBitwiseXor, _, _) => {
                return Err(nao(
                    "o ou exclusivo bit a bit (^ no MySQL, # no Postgres)",
                    para,
                ));
            }
            // O caminho JSON (`#>`, `#>>`) do Postgres
            (B::HashArrow | B::HashLongArrow, Dialeto::Postgres, Dialeto::Postgres) => {
                format!("{a} {op} {b}")
            }
            (B::HashArrow | B::HashLongArrow, Dialeto::Postgres, Dialeto::Mysql) => {
                let caminho = match r {
                    Expr::Value(v) => match &v.value {
                        Value::SingleQuotedString(t) => caminho_de_array(t),
                        _ => None,
                    },
                    Expr::Cast { expr, .. } => match &**expr {
                        Expr::Value(v) => match &v.value {
                            Value::SingleQuotedString(t) => caminho_de_array(t),
                            _ => None,
                        },
                        _ => None,
                    },
                    _ => None,
                }
                .ok_or_else(|| nao("o #> com caminho calculado", para))?;
                let extrai = format!("JSON_EXTRACT({a}, {})", self.texto(&caminho)?);
                if *op == B::HashLongArrow {
                    format!("JSON_UNQUOTE({extrai})")
                } else {
                    extrai
                }
            }
            (B::Arrow | B::LongArrow, _, _) => self.json(l, op, r)?,
            (outro, _, _) => {
                return Err(nao(
                    &format!(
                        "o operador {}",
                        super::seguro::forma_do_usuario(&outro.to_string())
                    ),
                    para,
                ));
            }
        })
    }

    // `j->'k'` / `j->>'k'` entre os dois (o MySQL usa o caminho `$.k`)
    fn json(&self, l: &Expr, op: &BinaryOperator, r: &Expr) -> Result<String, String> {
        let a = self.expr(l)?;
        let chave = match r {
            Expr::Value(v) => v.value.clone(),
            _ => return Err(nao("o -> com chave calculada", self.para)),
        };
        let longo = *op == BinaryOperator::LongArrow;
        match self.para {
            Dialeto::Mysql => {
                let caminho = match chave {
                    Value::SingleQuotedString(k) if simples(&k) => format!("$.{k}"),
                    Value::SingleQuotedString(k) => {
                        format!("$.\"{}\"", k.replace('\\', "\\\\").replace('"', "\\\""))
                    }
                    Value::Number(n, _) => format!("$[{n}]"),
                    _ => return Err(nao("o -> com essa chave", self.para)),
                };
                let extrai = format!("JSON_EXTRACT({a}, {})", self.texto(&caminho)?);
                Ok(if longo {
                    format!("JSON_UNQUOTE({extrai})")
                } else {
                    extrai
                })
            }
            Dialeto::Postgres => {
                let Value::SingleQuotedString(c) = chave else {
                    return Err(nao("o -> com essa chave", self.para));
                };
                let chave =
                    caminho_pg(&c).ok_or_else(|| nao(&format!("o caminho JSON {c}"), self.para))?;
                Ok(format!("{a} {} {chave}", if longo { "->>" } else { "->" }))
            }
        }
    }

    // ~ / REGEXP / REGEXP_LIKE: o MySQL compara sem caixa na collation padrão (_ci)
    fn regex(
        &self,
        e: &Expr,
        p: &Expr,
        flags: Option<&str>,
        negado: bool,
    ) -> Result<String, String> {
        let (a, b) = (self.expr(e)?, self.expr(p)?);
        let nao_txt = if negado { "NOT " } else { "" };
        match self.para {
            Dialeto::Mysql => Ok(match flags {
                Some(f) => format!("{nao_txt}REGEXP_LIKE({a}, {b}, {})", self.texto(f)?),
                None => format!("{nao_txt}REGEXP_LIKE({a}, {b})"),
            }),
            Dialeto::Postgres => {
                let com_caixa = match flags {
                    Some(f) if f.contains('c') => true,
                    Some(f) if f.contains('i') => false,
                    Some(f) if !f.is_empty() => {
                        return Err(nao(&format!("o REGEXP_LIKE com '{f}'"), self.para));
                    }
                    _ => self.collation_com_caixa(e),
                };
                let op = match (com_caixa, negado) {
                    (true, false) => "~",
                    (true, true) => "!~",
                    (false, false) => "~*",
                    (false, true) => "!~*",
                };
                Ok(format!("{a} {op} {b}"))
            }
        }
    }

    // A expressão é de inteiros (campo inteiro, número sem casas, e as contas entre eles)
    fn inteiro_tipado(&self, e: &Expr) -> bool {
        match e {
            Expr::Nested(x) => self.inteiro_tipado(x),
            Expr::UnaryOp { expr, .. } => self.inteiro_tipado(expr),
            Expr::Value(v) => {
                matches!(&v.value, Value::Number(n, _) if n.chars().all(|c| c.is_ascii_digit()))
            }
            Expr::Identifier(i) => self
                .tabela
                .colunas
                .iter()
                .find(|c| c.nome.eq_ignore_ascii_case(&i.value))
                .is_some_and(|c| {
                    let t = c.tipo.trim().to_lowercase();
                    let raiz = t.split(['(', ' ']).next().unwrap_or("");
                    matches!(
                        raiz,
                        "int"
                            | "integer"
                            | "bigint"
                            | "smallint"
                            | "tinyint"
                            | "mediumint"
                            | "int2"
                            | "int4"
                            | "int8"
                            | "serial"
                            | "bigserial"
                            | "smallserial"
                    ) && t != "tinyint(1)"
                }),
            Expr::BinaryOp { left, op, right } => {
                matches!(
                    op,
                    BinaryOperator::Plus
                        | BinaryOperator::Minus
                        | BinaryOperator::Multiply
                        | BinaryOperator::Modulo
                        | BinaryOperator::MyIntegerDivide
                ) && self.inteiro_tipado(left)
                    && self.inteiro_tipado(right)
                    || matches!(op, BinaryOperator::Divide)
                        && self.de == Dialeto::Postgres
                        && self.inteiro_tipado(left)
                        && self.inteiro_tipado(right)
            }
            _ => false,
        }
    }

    // O campo é de texto (text, varchar, char, citext)
    fn campo_texto(&self, nome: &str) -> bool {
        self.tabela
            .colunas
            .iter()
            .find(|c| c.nome.eq_ignore_ascii_case(nome))
            .is_some_and(|c| {
                let t = c.tipo.to_lowercase();
                [
                    "text",
                    "varchar",
                    "character",
                    "char",
                    "citext",
                    "tinytext",
                    "mediumtext",
                    "longtext",
                ]
                .iter()
                .any(|p| t.starts_with(p))
            })
    }

    // O campo de texto que, no MySQL, não diferencia caixa (a collation padrão, _ci)
    fn texto_ci(&self, e: &Expr) -> bool {
        match e {
            Expr::Nested(x) => self.texto_ci(x),
            Expr::Identifier(i) => self.campo_texto(&i.value) && !self.collation_com_caixa(e),
            _ => false,
        }
    }

    // LIKE/ILIKE (com ou sem ESCAPE, e o like_escape() do catálogo do Postgres) em cada destino
    fn like(
        &self,
        e: &Expr,
        p: &Expr,
        escape: Option<&Expr>,
        negado: bool,
        sem_caixa: bool,
    ) -> Result<String, String> {
        let (p, escape) = match (p, escape) {
            (Expr::Function(f), None) if nome_funcao(f) == "like_escape" => {
                match argumentos(f).as_deref() {
                    Some([padrao, esc]) => (*padrao, Some(*esc)),
                    _ => return Err(nao("o like_escape()", self.para)),
                }
            }
            _ => (p, escape),
        };
        let a = self.expr(e)?;
        let b = self.expr(p)?;
        let esc = escape
            .map(|x| self.expr(x).map(|t| format!(" ESCAPE {t}")))
            .transpose()?
            .unwrap_or_default();
        let nao_txt = if negado { "NOT " } else { "" };
        Ok(match self.para {
            Dialeto::Postgres => {
                // O LIKE do MySQL (collation _ci) não diferencia caixa: no Postgres é ILIKE
                let sem_caixa =
                    sem_caixa || self.de == Dialeto::Mysql && !self.collation_com_caixa(e);
                format!(
                    "{a} {nao_txt}{}LIKE {b}{esc}",
                    if sem_caixa { "I" } else { "" }
                )
            }
            Dialeto::Mysql if self.mesmo() => format!("{a} {nao_txt}LIKE {b}{esc}"),
            Dialeto::Mysql if sem_caixa => format!("LOWER({a}) {nao_txt}LIKE LOWER({b}){esc}"),
            // O LIKE do Postgres diferencia caixa; o do MySQL (_ci) não: compara os bytes
            Dialeto::Mysql => {
                format!("CAST({a} AS BINARY) {nao_txt}LIKE CAST({b} AS BINARY){esc}")
            }
        })
    }

    // O campo da expressão tem collation que diferencia caixa (_bin, _cs)
    fn collation_com_caixa(&self, e: &Expr) -> bool {
        let nome = match e {
            Expr::Identifier(i) => i.value.clone(),
            Expr::Nested(x) => return self.collation_com_caixa(x),
            _ => return false,
        };
        self.tabela
            .colunas
            .iter()
            .find(|c| c.nome.eq_ignore_ascii_case(&nome))
            .is_some_and(|c| {
                let t = c.tipo.to_lowercase();
                t.contains("_bin") || t.contains("_cs")
            })
    }

    fn caso(
        &self,
        operando: Option<&Expr>,
        condicoes: &[sqlparser::ast::CaseWhen],
        senao: Option<&Expr>,
    ) -> Result<String, String> {
        // MySQL → Postgres: um CASE que mistura condição e 0/1 nos resultados é booleano
        // lá; aqui os 0/1 viram FALSE/TRUE (o Postgres não junta integer com boolean)
        let booleano = self.para == Dialeto::Postgres
            && !self.mesmo()
            && (condicoes.iter().any(|c| self.booleano(&c.result))
                || senao.is_some_and(|x| self.booleano(x)));
        let resultado = |x: &Expr| -> Result<String, String> {
            if booleano && let Some(n) = zero_ou_um(x) {
                return Ok(if n == 1 { "TRUE" } else { "FALSE" }.into());
            }
            self.expr(x)
        };
        let mut s = String::from("CASE");
        if let Some(o) = operando {
            s.push(' ');
            s.push_str(&self.expr(o)?);
        }
        for c in condicoes {
            s.push_str(&format!(
                " WHEN {} THEN {}",
                self.expr(&c.condition)?,
                resultado(&c.result)?
            ));
        }
        if let Some(e) = senao {
            s.push_str(&format!(" ELSE {}", resultado(e)?));
        }
        s.push_str(" END");
        Ok(s)
    }

    fn cast(&self, e: &Expr, tipo: &DataType) -> Result<String, String> {
        let t = tipo.to_string().to_lowercase();
        let raiz = t.split('(').next().unwrap_or("").trim().to_string();
        let parenteses = t.find('(').map(|i| t[i..].to_string()).unwrap_or_default();
        // O texto convertido em intervalo (`'7 days'::interval`)
        if raiz == "interval" {
            if let Expr::Value(v) = e
                && let Value::SingleQuotedString(s) = &v.value
            {
                return self.intervalo_de_texto(s);
            }
            return Err(nao("o cast para interval", self.para));
        }
        if self.mesmo() {
            return Ok(match self.para {
                Dialeto::Postgres => format!("CAST({} AS {tipo})", self.expr(e)?),
                Dialeto::Mysql => format!(
                    "CAST({} AS {})",
                    self.expr(e)?,
                    tipo.to_string().to_uppercase()
                ),
            });
        }
        let texto = matches!(
            raiz.as_str(),
            "text" | "varchar" | "character varying" | "char" | "character" | "bpchar" | "citext"
        );
        // O texto literal convertido em texto: o próprio texto
        if texto
            && let Expr::Value(v) = e
            && matches!(v.value, Value::SingleQuotedString(_))
        {
            return self.expr(e);
        }
        let destino = match self.para {
            Dialeto::Mysql => match raiz.as_str() {
                _ if texto => "CHAR".to_string(),
                "integer" | "int" | "int4" | "bigint" | "int8" | "smallint" | "int2" => {
                    "SIGNED".into()
                }
                // Sem precisão, o DECIMAL do MySQL é (10,0) e cortaria as casas
                "numeric" | "decimal" if parenteses.is_empty() => {
                    if inteiro(e).is_some() {
                        return self.expr(e);
                    }
                    "DECIMAL(65,30)".into()
                }
                "numeric" | "decimal" => format!("DECIMAL{}", parenteses.replace(' ', "")),
                "date" => "DATE".into(),
                "time" | "time without time zone" => "TIME".into(),
                "timestamp" | "timestamp without time zone" => "DATETIME".into(),
                "json" | "jsonb" => "JSON".into(),
                "double precision" | "float8" | "real" | "float4" => "DOUBLE".into(),
                _ => return Err(nao(&format!("o cast para {t}"), self.para)),
            },
            Dialeto::Postgres => match raiz.as_str() {
                "char" | "varchar" | "nchar" => "text".into(),
                "signed" | "signed integer" | "unsigned" | "unsigned integer" => "bigint".into(),
                "decimal" | "numeric" => format!("numeric{}", parenteses.replace(' ', "")),
                "date" => "date".into(),
                "time" => "time".into(),
                "datetime" => "timestamp".into(),
                "json" => "jsonb".into(),
                "double" | "float" | "real" => "double precision".into(),
                _ => return Err(nao(&format!("o cast para {t}"), self.para)),
            },
        };
        Ok(format!("CAST({} AS {destino})", self.expr(e)?))
    }

    fn intervalo(&self, iv: &sqlparser::ast::Interval) -> Result<String, String> {
        if iv.last_field.is_some() || iv.fractional_seconds_precision.is_some() {
            return Err(nao("o intervalo com faixa", self.para));
        }
        match (&*iv.value, &iv.leading_field) {
            (Expr::Value(v), campo) => {
                let n = match &v.value {
                    Value::Number(n, _) => n.clone(),
                    Value::SingleQuotedString(s) => s.clone(),
                    outro => return Err(nao(&format!("o intervalo {outro}"), self.para)),
                };
                match campo {
                    Some(c) => {
                        let unidade = unidade(&c.to_string())
                            .ok_or_else(|| nao(&format!("o intervalo em {c}"), self.para))?;
                        let n: i64 = n
                            .trim()
                            .parse()
                            .map_err(|_| nao(&format!("o intervalo {n}"), self.para))?;
                        Ok(self.escrever_intervalo(n, unidade))
                    }
                    None => self.intervalo_de_texto(&n),
                }
            }
            _ => Err(nao("o intervalo calculado", self.para)),
        }
    }

    // '7 days', '1 hour', '2 mons' → o intervalo do destino (um número e uma unidade só)
    fn intervalo_de_texto(&self, s: &str) -> Result<String, String> {
        let partes: Vec<&str> = s.split_whitespace().collect();
        let [n, u] = partes.as_slice() else {
            return Err(nao(&format!("o intervalo '{s}'"), self.para));
        };
        let n: i64 = n
            .parse()
            .map_err(|_| nao(&format!("o intervalo '{s}'"), self.para))?;
        let unidade = unidade(u).ok_or_else(|| nao(&format!("o intervalo '{s}'"), self.para))?;
        Ok(self.escrever_intervalo(n, unidade))
    }

    fn escrever_intervalo(&self, n: i64, unidade: &str) -> String {
        match self.para {
            Dialeto::Mysql => format!("INTERVAL {n} {unidade}"),
            Dialeto::Postgres => format!("INTERVAL '{n} {}'", unidade.to_lowercase()),
        }
    }

    fn funcao(&self, f: &Function) -> Result<String, String> {
        let para = self.para;
        let nome = nome_funcao(f);
        let args: Vec<&Expr> = match &f.args {
            FunctionArguments::None => Vec::new(),
            FunctionArguments::List(l) => {
                if l.duplicate_treatment.is_some() || !l.clauses.is_empty() {
                    return Err(nao(&format!("a função {nome}() com cláusulas"), para));
                }
                l.args
                    .iter()
                    .map(|a| match a {
                        FunctionArg::Unnamed(FunctionArgExpr::Expr(x)) => Ok(x),
                        _ => Err(nao(&format!("o argumento de {nome}()"), para)),
                    })
                    .collect::<Result<_, _>>()?
            }
            FunctionArguments::Subquery(_) => {
                return Err(nao(&format!("a função {nome}() com subconsulta"), para));
            }
        };
        if f.filter.is_some() || f.over.is_some() || !f.within_group.is_empty() {
            return Err(nao(&format!("a função {nome}() de agregação"), para));
        }
        let sem_parenteses = matches!(f.args, FunctionArguments::None);
        let a = |i: usize| -> Result<String, String> {
            args.get(i)
                .map(|x| self.expr(x))
                .unwrap_or_else(|| Err(nao(&format!("{nome}() sem o argumento"), para)))
        };
        let todos = || -> Result<String, String> {
            self.lista(&args.iter().map(|x| (*x).clone()).collect::<Vec<_>>())
        };
        // No mesmo dialeto: a função que o seguro aceitou vai igual
        if self.mesmo() {
            return Ok(if sem_parenteses {
                nome.to_uppercase()
            } else {
                format!("{nome}({})", todos()?)
            });
        }
        // As que são iguais nos dois (mesmo nome, mesmo resultado)
        const IGUAIS: &[&str] = &[
            "lower",
            "upper",
            "coalesce",
            "nullif",
            "abs",
            "round",
            "floor",
            "ceil",
            "ceiling",
            "greatest",
            "least",
            "concat_ws",
            "left",
            "right",
            "replace",
            "reverse",
            "repeat",
            "lpad",
            "rpad",
            "ltrim",
            "rtrim",
            "trim",
            "mod",
            "power",
            "sqrt",
            "sign",
            "exp",
            "ln",
            "log10",
            "char_length",
            "character_length",
        ];
        if IGUAIS.contains(&nome.as_str()) && !sem_parenteses {
            return Ok(format!("{}({})", nome.to_uppercase(), todos()?));
        }
        Ok(match (self.de, nome.as_str()) {
            // Hora e data
            (_, "now") => "NOW()".into(),
            (_, "current_timestamp") | (_, "localtimestamp") => "CURRENT_TIMESTAMP".into(),
            (_, "current_date") | (Dialeto::Mysql, "curdate") => "CURRENT_DATE".into(),
            (_, "current_time") | (Dialeto::Mysql, "curtime") => "CURRENT_TIME".into(),
            // O usuário: no MySQL é usuario@host, no Postgres só o papel
            (_, "current_user" | "session_user" | "current_role" | "user") => {
                return Err(nao(
                    "o current_user (no MySQL é usuário@host, no Postgres o nome do papel)",
                    para,
                ));
            }
            // Texto
            (Dialeto::Postgres, "length") => format!("CHAR_LENGTH({})", a(0)?),
            (Dialeto::Postgres, "octet_length") => format!("LENGTH({})", a(0)?),
            (Dialeto::Mysql, "length") => format!("octet_length({})", a(0)?),
            (Dialeto::Postgres, "substr") => format!("SUBSTRING({})", todos()?),
            (Dialeto::Mysql, "substr" | "substring" | "mid") => format!("substr({})", todos()?),
            (Dialeto::Postgres, "btrim") if args.len() == 1 => format!("TRIM({})", a(0)?),
            (Dialeto::Postgres, "strpos") => format!("LOCATE({}, {})", a(1)?, a(0)?),
            (Dialeto::Mysql, "locate") if args.len() == 2 => {
                format!("strpos({}, {})", a(1)?, a(0)?)
            }
            (Dialeto::Mysql, "instr") => format!("strpos({}, {})", a(0)?, a(1)?),
            (Dialeto::Mysql, "lcase") => format!("lower({})", a(0)?),
            (Dialeto::Mysql, "ucase") => format!("upper({})", a(0)?),
            // CONCAT do MySQL dá NULL com um NULL (o do Postgres pula): o || faz igual
            (Dialeto::Mysql, "concat") => {
                let partes = args
                    .iter()
                    .map(|x| self.expr(x).map(|s| format!("({s})")))
                    .collect::<Result<Vec<_>, _>>()?;
                if partes.is_empty() {
                    return Err(nao("o CONCAT vazio", para));
                }
                format!("({})", partes.join(" || "))
            }
            // O concat do Postgres pula o NULL; o do MySQL não: CONCAT_WS('') pula igual
            (Dialeto::Postgres, "concat") => format!("CONCAT_WS('', {})", todos()?),
            (Dialeto::Mysql, "ifnull") => format!("COALESCE({}, {})", a(0)?, a(1)?),
            (Dialeto::Mysql, "if") if args.len() == 3 => {
                // Um lado booleano: o 0/1 do outro vira FALSE/TRUE (o Postgres não junta os dois)
                let booleano = self.booleano(args[1]) || self.booleano(args[2]);
                let lado = |x: &Expr| -> Result<String, String> {
                    match zero_ou_um(x) {
                        Some(n) if booleano => Ok(if n == 1 { "TRUE" } else { "FALSE" }.into()),
                        _ => self.expr(x),
                    }
                };
                format!(
                    "CASE WHEN {} THEN {} ELSE {} END",
                    a(0)?,
                    lado(args[1])?,
                    lado(args[2])?
                )
            }
            (Dialeto::Postgres, "pow") => format!("POWER({})", todos()?),
            (Dialeto::Mysql, "pow") => format!("power({})", todos()?),
            // Identificadores
            (Dialeto::Postgres, "gen_random_uuid" | "uuid_generate_v4") => "UUID()".into(),
            (Dialeto::Mysql, "uuid") => "gen_random_uuid()".into(),
            // Expressão regular
            (_, "regexp_like") if args.len() >= 2 => {
                let flags = match args.get(2) {
                    Some(Expr::Value(v)) => match &v.value {
                        Value::SingleQuotedString(s) => Some(s.clone()),
                        _ => return Err(nao("o REGEXP_LIKE com opções calculadas", para)),
                    },
                    Some(_) => return Err(nao("o REGEXP_LIKE com opções calculadas", para)),
                    None => None,
                };
                self.regex(args[0], args[1], flags.as_deref(), false)?
            }
            // JSON
            (Dialeto::Postgres, "jsonb_build_object" | "json_build_object") => {
                format!("JSON_OBJECT({})", todos()?)
            }
            (Dialeto::Postgres, "jsonb_build_array" | "json_build_array") => {
                format!("JSON_ARRAY({})", todos()?)
            }
            (Dialeto::Mysql, "json_object") => format!("jsonb_build_object({})", todos()?),
            (Dialeto::Mysql, "json_array") => format!("jsonb_build_array({})", todos()?),
            (Dialeto::Mysql, "json_extract") if args.len() == 2 => {
                self.json(args[0], &BinaryOperator::Arrow, args[1])?
            }
            (Dialeto::Mysql, "json_unquote") if args.len() == 1 => match args[0] {
                Expr::Function(g) if nome_funcao(g) == "json_extract" => {
                    let FunctionArguments::List(l) = &g.args else {
                        return Err(nao("o JSON_UNQUOTE", para));
                    };
                    let [
                        FunctionArg::Unnamed(FunctionArgExpr::Expr(j)),
                        FunctionArg::Unnamed(FunctionArgExpr::Expr(c)),
                    ] = l.args.as_slice()
                    else {
                        return Err(nao("o JSON_UNQUOTE", para));
                    };
                    self.json(j, &BinaryOperator::LongArrow, c)?
                }
                _ => return Err(nao("o JSON_UNQUOTE", para)),
            },
            // Data: DATE_ADD/DATE_SUB com INTERVAL
            (Dialeto::Mysql, "date_add" | "adddate") if args.len() == 2 => {
                format!("({} + {})", a(0)?, a(1)?)
            }
            (Dialeto::Mysql, "date_sub" | "subdate") if args.len() == 2 => {
                format!("({} - {})", a(0)?, a(1)?)
            }
            _ => return Err(nao(&format!("a função {nome}()"), para)),
        })
    }
}
// #endregion

// #region Auxiliares
fn nome_funcao(f: &Function) -> String {
    f.name
        .to_string()
        .trim_matches(|c| c == '"' || c == '`')
        .rsplit('.')
        .next()
        .unwrap_or("")
        .trim_matches(|c| c == '"' || c == '`')
        .to_lowercase()
}

// Os itens de `ARRAY[...]` (com cast e parênteses em volta, como o catálogo devolve)
fn elementos(e: &Expr) -> Option<Vec<Expr>> {
    match e {
        Expr::Nested(x) => elementos(x),
        Expr::Cast { expr, .. } => elementos(expr),
        Expr::Array(a) => Some(a.elem.clone()),
        _ => None,
    }
}

// `'a'::varchar` → `'a'`; `("campo")::text` → `"campo"` (no IN o cast para texto não muda nada)
fn sem_cast_de_texto(e: &Expr, literal: bool) -> Expr {
    let texto = |t: &DataType| {
        let t = t.to_string().to_lowercase();
        t == "text" || t.starts_with("character varying") || t.starts_with("varchar")
    };
    match e {
        Expr::Cast {
            expr, data_type, ..
        } if texto(data_type) => {
            let dentro = match &**expr {
                Expr::Nested(x) => &**x,
                x => x,
            };
            let ok = if literal {
                matches!(dentro, Expr::Value(v) if matches!(v.value, Value::SingleQuotedString(_)))
            } else {
                matches!(dentro, Expr::Identifier(_))
            };
            if ok { dentro.clone() } else { e.clone() }
        }
        Expr::Nested(x) if !literal => match sem_cast_de_texto(x, false) {
            Expr::Identifier(i) => Expr::Identifier(i),
            _ => e.clone(),
        },
        _ => e.clone(),
    }
}

// Os argumentos simples de uma função
fn argumentos(f: &Function) -> Option<Vec<&Expr>> {
    let FunctionArguments::List(l) = &f.args else {
        return None;
    };
    l.args
        .iter()
        .map(|a| match a {
            FunctionArg::Unnamed(FunctionArgExpr::Expr(x)) => Some(x),
            _ => None,
        })
        .collect()
}

// Um texto entre aspas (com ou sem cast para texto)
fn eh_texto(e: &Expr) -> bool {
    match e {
        Expr::Nested(x) => eh_texto(x),
        Expr::Cast { expr, .. } => eh_texto(expr),
        Expr::Value(v) => matches!(v.value, Value::SingleQuotedString(_)),
        _ => false,
    }
}

// '{a,b,0}' (o caminho do #> do Postgres) → '$.a.b[0]'
fn caminho_de_array(t: &str) -> Option<String> {
    let dentro = t.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut caminho = String::from("$");
    for parte in dentro.split(',').map(str::trim) {
        if parte.is_empty() {
            return None;
        }
        if parte.chars().all(|c| c.is_ascii_digit()) {
            caminho.push_str(&format!("[{parte}]"));
        } else if simples(parte) {
            caminho.push_str(&format!(".{parte}"));
        } else {
            return None;
        }
    }
    Some(caminho)
}

fn eh_case(e: &Expr) -> bool {
    match e {
        Expr::Nested(x) => eh_case(x),
        Expr::Case { .. } => true,
        _ => false,
    }
}

fn zero_ou_um(e: &Expr) -> Option<i64> {
    match e {
        Expr::Nested(x) => zero_ou_um(x),
        Expr::Value(v) => match &v.value {
            Value::Number(n, _) if n == "0" || n == "1" => n.parse().ok(),
            _ => None,
        },
        _ => None,
    }
}

fn inteiro(e: &Expr) -> Option<i64> {
    match e {
        Expr::Nested(x) => inteiro(x),
        Expr::Value(v) => match &v.value {
            Value::Number(n, _) => n.parse().ok(),
            _ => None,
        },
        _ => None,
    }
}

// CURRENT_DATE, um campo date ou um cast para date
fn eh_data(e: &Expr, t: &Tabela) -> bool {
    match e {
        Expr::Nested(x) => eh_data(x, t),
        Expr::Function(f) => matches!(nome_funcao(f).as_str(), "current_date"),
        Expr::Cast { data_type, .. } => data_type.to_string().eq_ignore_ascii_case("date"),
        Expr::Identifier(i) => t
            .colunas
            .iter()
            .find(|c| c.nome.eq_ignore_ascii_case(&i.value))
            .is_some_and(|c| c.tipo.trim().eq_ignore_ascii_case("date")),
        _ => false,
    }
}

fn simples(k: &str) -> bool {
    k.chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

// `$.k` / `$."k"` / `$[n]` → a chave do Postgres ('k' ou n)
fn caminho_pg(c: &str) -> Option<String> {
    if let Some(n) = c.strip_prefix("$[").and_then(|r| r.strip_suffix(']')) {
        return n.parse::<i64>().ok().map(|n| n.to_string());
    }
    let k = c.strip_prefix("$.")?;
    let k = if let Some(q) = k.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        if q.contains('"') || q.contains('\\') {
            return None;
        }
        q.to_string()
    } else if simples(k) {
        k.to_string()
    } else {
        return None;
    };
    Some(format!("'{}'", k.replace('\'', "''")))
}

// A unidade do intervalo (no singular, como o MySQL escreve)
fn unidade(u: &str) -> Option<&'static str> {
    Some(match u.to_lowercase().trim_end_matches('s') {
        "year" | "yr" | "y" => "YEAR",
        "mon" | "month" => "MONTH",
        "week" | "w" => "WEEK",
        "day" | "d" => "DAY",
        "hour" | "h" | "hr" => "HOUR",
        "minute" | "min" | "m" => "MINUTE",
        "second" | "sec" => "SECOND",
        _ => return None,
    })
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::Coluna;

    fn t() -> Tabela {
        Tabela {
            nome: "t".into(),
            colunas: ["nivel", "status", "group", "dia", "estado", "preco", "nome"]
                .iter()
                .map(|n| Coluna {
                    nome: n.to_string(),
                    tipo: match *n {
                        "dia" => "date".into(),
                        "group" => "varchar(20)".into(),
                        _ => "int".into(),
                    },
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn pg_para_mysql() {
        let p = |e: &str, u| traduzir(e, Dialeto::Postgres, Dialeto::Mysql, &t(), u);
        assert_eq!(
            p(
                "CASE WHEN nivel > 5 THEN status = 'alto' ELSE true END",
                Uso::Check
            )
            .unwrap(),
            "(CASE WHEN `nivel` > 5 THEN `status` = 'alto' ELSE TRUE END) <> 0"
        );
        assert_eq!(
            p("(now() + '7 days'::interval)", Uso::Padrao).unwrap(),
            "(NOW() + INTERVAL 7 DAY)"
        );
        assert_eq!(
            p("(CURRENT_DATE - 1)", Uso::Padrao).unwrap(),
            "(CURRENT_DATE - INTERVAL 1 DAY)"
        );
        assert_eq!(
            p("((\"group\")::text = ANY ((ARRAY['geral'::character varying, 'vip'::character varying])::text[]))", Uso::Check).unwrap(),
            "(`group` IN ('geral', 'vip'))"
        );
        assert_eq!(
            p("nome ~* '^a'", Uso::Check).unwrap(),
            "REGEXP_LIKE(`nome`, '^a', 'i')"
        );
        assert!(p("CURRENT_USER", Uso::Padrao).is_err());
        assert!(p("initcap('a')", Uso::Padrao).is_err());
    }

    #[test]
    fn mysql_para_pg() {
        let m = |e: &str, u| traduzir(e, Dialeto::Mysql, Dialeto::Postgres, &t(), u);
        assert_eq!(
            m(
                "((case when (estado = 'B') then (preco > 0) else 1 end) = 1)",
                Uso::Check
            )
            .unwrap(),
            "(((CASE WHEN (\"estado\" = 'B') THEN (\"preco\" > 0) ELSE TRUE END)))"
        );
        assert_eq!(
            m("nome regexp '^[a-z]*$'", Uso::Check).unwrap(),
            "\"nome\" ~* '^[a-z]*$'"
        );
        assert_eq!(
            m("(now() + interval 7 day)", Uso::Padrao).unwrap(),
            "(NOW() + INTERVAL '7 day')"
        );
        assert_eq!(
            m("j->>'$.tipo'", Uso::Calculada).unwrap(),
            "\"j\" ->> 'tipo'"
        );
        assert_eq!(
            m("(if((nivel > 100),(status = 'alto'),1) = 1)", Uso::Check).unwrap(),
            "((CASE WHEN (\"nivel\" > 100) THEN (\"status\" = 'alto') ELSE TRUE END))"
        );
        assert_eq!(
            m("(curdate() + interval 1 day)", Uso::Padrao).unwrap(),
            "(CURRENT_DATE + INTERVAL '1 day')"
        );
        assert_eq!(
            m("locate('@', nome) > 1", Uso::Check).unwrap(),
            "strpos(\"nome\", '@') > 1"
        );
        // No mesmo dialeto: os nomes reservados ganham crase
        assert_eq!(
            traduzir(
                "concat(group,'-',desc)",
                Dialeto::Mysql,
                Dialeto::Mysql,
                &t(),
                Uso::Calculada
            )
            .unwrap(),
            "concat(`group`, '-', `desc`)"
        );
    }
}
