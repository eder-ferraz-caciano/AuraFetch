#[allow(unused_imports)]
use super::*;

// #region Caminho JSON
/// Um pedaço do caminho: campo ou índice.
#[derive(Debug, PartialEq)]
pub(super) enum Parte {
    Campo(String),
    Indice(usize),
}

// Quebra "$.data.items[0]['id']" em partes
pub(super) fn partes(caminho: &str) -> Result<Vec<Parte>, String> {
    let c = caminho.trim();
    if c.contains("..") {
        return Err(format!(
            "caminho {}: a descida recursiva ($..) não é suportada; escreva o caminho inteiro, como $.data.token",
            v(caminho)
        ));
    }
    let c = c.strip_prefix('$').unwrap_or(c);
    let mut saida = Vec::new();
    let mut atual = String::new();
    let mut chars = c.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '.' => {
                if !atual.is_empty() {
                    saida.push(Parte::Campo(std::mem::take(&mut atual)));
                }
            }
            '[' => {
                if !atual.is_empty() {
                    saida.push(Parte::Campo(std::mem::take(&mut atual)));
                }
                let mut dentro = String::new();
                loop {
                    match chars.next() {
                        Some(']') => break,
                        Some(x) => dentro.push(x),
                        None => return Err(format!("caminho {} com [ sem ]", v(caminho))),
                    }
                }
                let d = dentro.trim();
                if let Ok(i) = d.parse::<usize>() {
                    saida.push(Parte::Indice(i));
                } else {
                    let nome = sem_aspas(d);
                    if nome.is_empty() || nome == d {
                        return Err(format!("caminho {}: use [0] ou ['campo']", v(caminho)));
                    }
                    saida.push(Parte::Campo(nome.into()));
                }
            }
            _ => atual.push(ch),
        }
    }
    if !atual.is_empty() {
        saida.push(Parte::Campo(atual));
    }
    Ok(saida)
}

// Confere a sintaxe do caminho sem um JSON (para recusar a suíte na carga)
pub fn validar_caminho(caminho: &str) -> Result<(), String> {
    let c = caminho.trim();
    if c.is_empty() || c == "$" {
        return Ok(());
    }
    let partes = partes(c)?;
    if partes.is_empty() || c.ends_with('.') || c.contains("..") {
        return Err(format!(
            "caminho {} incompleto (ex.: $.dados[0].id)",
            v(caminho)
        ));
    }
    Ok(())
}

// O valor no caminho (None se algum pedaço não existir)
pub fn no_caminho<'a>(raiz: &'a Value, caminho: &str) -> Option<&'a Value> {
    let mut v = raiz;
    for p in partes(caminho).ok()? {
        v = match p {
            Parte::Campo(c) => v.get(c.as_str())?,
            Parte::Indice(i) => v.get(i)?,
        };
    }
    Some(v)
}

// O valor como texto para variável (string sem aspas; o resto em JSON)
pub(super) fn como_texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    }
}
// #endregion
