#[allow(unused_imports)]
use super::*;

// #region Conversão de scripts
/// O que a conversão de um script antigo produziu.
#[derive(Debug, Default, PartialEq)]
pub struct Conversao {
    /// Linhas do Runner (definir, extrações, asserções).
    pub linhas: Vec<String>,
    /// As linhas do script que não viraram passo (vão como comentário).
    pub nao_convertidas: Vec<String>,
}

// Converte os casos simples de um script do Postman/AuraFetch em linhas do Runner
pub fn converter_script(codigo: &str) -> Conversao {
    let mut c = Conversao::default();
    let mut apelidos: Vec<String> = Vec::new();
    for bruta in codigo.lines() {
        let linha = bruta.trim().trim_end_matches(';').trim();
        if linha.is_empty()
            || linha.starts_with("//")
            || linha == "});"
            || linha == "})"
            || linha == "}"
        {
            continue;
        }
        // pm.test("nome", function () {  → só o invólucro
        if (linha.starts_with("pm.test(") || linha.starts_with("test("))
            && (linha.ends_with('{') || linha.ends_with("=> {"))
        {
            continue;
        }
        // const dados = pm.response.json()
        if let Some(nome) = apelido_de_json(linha) {
            apelidos.push(nome);
            continue;
        }
        match converter_linha(linha, &apelidos) {
            Some(l) => c.linhas.push(l),
            None => c.nao_convertidas.push(bruta.trim().to_string()),
        }
    }
    c
}

// "const x = pm.response.json()" → Some("x")
pub(super) fn apelido_de_json(linha: &str) -> Option<String> {
    let resto = ["const ", "let ", "var "]
        .iter()
        .find_map(|p| linha.strip_prefix(p))?;
    let (nome, valor) = resto.split_once('=')?;
    let valor = valor.trim();
    (valor == "pm.response.json()" || valor == "JSON.parse(responseBody)")
        .then(|| nome.trim().to_string())
}

// Uma linha do script → uma linha do Runner (None se não for um caso simples)
pub(super) fn converter_linha(linha: &str, apelidos: &[String]) -> Option<String> {
    let alvos = [
        ("pm.environment.set(", "ambiente"),
        ("pm.globals.set(", "global"),
        ("pm.collectionVariables.set(", "ambiente"),
        ("pm.variables.set(", "ambiente"),
        ("aurafetch.setEnv(", "ambiente"),
        ("aurafetch.setGlobal(", "global"),
        ("aurafetch.setVar(", "ambiente"),
    ];
    for (prefixo, escopo) in alvos {
        if let Some(args) = linha
            .strip_prefix(prefixo)
            .and_then(|r| r.strip_suffix(')'))
        {
            let (nome, valor) = dividir_args(args)?;
            let nome = literal_texto(&nome)?;
            if let Some(origem) = origem_js(&valor, apelidos) {
                return Some(format!("{nome} = {origem} -> {escopo}"));
            }
            let lit = literal_valor(&valor)?;
            return Some(format!("definir {nome} = {lit} -> {escopo}"));
        }
    }
    // pm.response.to.have.status(200)
    if let Some(s) = linha
        .strip_prefix("pm.response.to.have.status(")
        .and_then(|r| r.strip_suffix(')'))
    {
        return s
            .trim()
            .parse::<u16>()
            .ok()
            .map(|n| format!("espera status = {n}"));
    }
    // pm.expect(X).to.equal(Y) / .to.eql(Y) / .to.include(Y) / .to.be.below(Y) / .to.exist
    let dentro = linha
        .strip_prefix("pm.expect(")
        .or_else(|| linha.strip_prefix("expect("))?;
    let (x, cauda) = fechar_parenteses(dentro)?;
    let x = x.trim();
    let (op, y) = if let Some(y) = cauda
        .strip_prefix(".to.equal(")
        .or(cauda.strip_prefix(".to.eql("))
        .or(cauda.strip_prefix(".to.be.equal("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("=", y.trim())
    } else if let Some(y) = cauda
        .strip_prefix(".to.not.equal(")
        .or(cauda.strip_prefix(".to.not.eql("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("!=", y.trim())
    } else if let Some(y) = cauda
        .strip_prefix(".to.include(")
        .or(cauda.strip_prefix(".to.contain("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("contém", y.trim())
    } else if let Some(y) = cauda
        .strip_prefix(".to.be.below(")
        .or(cauda.strip_prefix(".to.be.lessThan("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("<", y.trim())
    } else if cauda == ".to.exist" || cauda == ".to.be.ok" {
        ("existe", "")
    } else {
        return None;
    };
    let valor = if op == "existe" {
        String::new()
    } else {
        literal_valor(y)?
    };
    match x {
        "pm.response.code" | "pm.response.status" | "responseCode.code" => {
            let n: u16 = valor.parse().ok()?;
            Some(format!("espera status {op} {n}"))
        }
        "pm.response.responseTime" | "responseTime" if op == "<" => {
            Some(format!("espera tempo < {valor}ms"))
        }
        _ => {
            let origem = origem_js(x, apelidos)?;
            let resto = if op == "existe" {
                "existe".to_string()
            } else {
                format!("{op} {valor}")
            };
            Some(format!("espera {origem} {resto}"))
        }
    }
}

// pm.response.json().a.b / dados.a / pm.response.headers.get("X") / pm.response.code → origem do Runner
pub(super) fn origem_js(expr: &str, apelidos: &[String]) -> Option<String> {
    let e = expr.trim();
    if e == "pm.response.code" || e == "pm.response.status" {
        return Some("status".into());
    }
    if e == "pm.response.text()" || e == "responseBody" {
        return Some("corpo".into());
    }
    if let Some(h) = e
        .strip_prefix("pm.response.headers.get(")
        .and_then(|r| r.strip_suffix(')'))
    {
        return Some(format!("header {}", literal_texto(h)?));
    }
    let cauda = e.strip_prefix("pm.response.json()").or_else(|| {
        apelidos.iter().find_map(|a| {
            e.strip_prefix(a.as_str())
                .filter(|r| r.is_empty() || r.starts_with(['.', '[']))
        })
    })?;
    let caminho = format!("${}", cauda.replace("[\"", "['").replace("\"]", "']"));
    partes(&caminho).ok()?;
    Some(format!("json {caminho}"))
}

// Divide "a, b" no primeiro nível (respeita aspas e parênteses)
pub(super) fn dividir_args(args: &str) -> Option<(String, String)> {
    let mut nivel = 0i32;
    let mut aspas: Option<char> = None;
    for (i, ch) in args.char_indices() {
        match (aspas, ch) {
            (Some(q), c) if c == q => aspas = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => aspas = Some(ch),
            (None, '(' | '[' | '{') => nivel += 1,
            (None, ')' | ']' | '}') => nivel -= 1,
            (None, ',') if nivel == 0 => {
                return Some((args[..i].trim().into(), args[i + 1..].trim().into()));
            }
            _ => {}
        }
    }
    None
}

// "(x).to…" → ("x", ".to…") a partir do texto logo depois do "("
pub(super) fn fechar_parenteses(texto: &str) -> Option<(&str, &str)> {
    let mut nivel = 1i32;
    let mut aspas: Option<char> = None;
    for (i, ch) in texto.char_indices() {
        match (aspas, ch) {
            (Some(q), c) if c == q => aspas = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => aspas = Some(ch),
            (None, '(') => nivel += 1,
            (None, ')') => {
                nivel -= 1;
                if nivel == 0 {
                    return Some((&texto[..i], &texto[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

// 'x' ou "x" → x (só literal de texto simples, sem ${})
pub(super) fn literal_texto(t: &str) -> Option<String> {
    let t = t.trim();
    let s = sem_aspas(t);
    (s.len() + 2 == t.len() && !s.contains("${") && nome_valido(s)).then(|| s.to_string())
}

// Literal JS (texto, número, booleano) → valor do Runner
pub(super) fn literal_valor(t: &str) -> Option<String> {
    let t = t.trim();
    if t == "true" || t == "false" || t == "null" || t.parse::<f64>().is_ok() {
        return Some(t.into());
    }
    let s = sem_aspas(t);
    (s.len() + 2 == t.len() && !s.contains("${") && !s.contains('\n')).then(|| format!("\"{s}\""))
}
// #endregion
