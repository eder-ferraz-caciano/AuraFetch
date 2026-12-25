//! A máscara dos segredos: troca por ••• o segredo em qualquer forma em que ele apareça num
//! texto de relatório (puro, JSON, JSON com \u, JSON escapado duas vezes, URL, HTML e base64,
//! inclusive dentro de "usuario:senha"), e os valores de campos JSON com nome de segredo.

use base64::Engine;
use serde_json::Value;

// #region Constantes
/// O que entra no lugar do segredo.
pub const MASCARA: &str = "•••";
/// Abaixo disto (em bytes) o segredo não é procurado no texto livre (apagaria letras soltas).
pub const MINIMO: usize = 3;
// #endregion

// #region Texto livre
// O texto com todo segredo (com tamanho mínimo) trocado por •••, em qualquer codificação
pub fn mascarar_texto(texto: &str, segredos: &[String]) -> String {
    let mut t = credenciais(texto);
    let validos: Vec<&String> = segredos.iter().filter(|s| s.len() >= MINIMO).collect();
    if validos.is_empty() {
        return t;
    }
    // Os mais longos primeiro (um segredo que contém outro some inteiro)
    let mut ordenados = validos.clone();
    ordenados.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for s in &ordenados {
        for agulha in formas(s) {
            t = trocar_flexivel(&t, agulha.as_bytes());
        }
    }
    trocar_base64(&t, &ordenados)
}

// "Basic xxx", "Bearer xxx"… em qualquer texto: a credencial some (mesmo curta ou desconhecida)
fn credenciais(texto: &str) -> String {
    let padrao = regex::Regex::new(
        r"(?i)\b(basic|bearer|digest|token|negotiate|apikey)(\s+)([A-Za-z0-9._~+/=\-]{2,}|[^\s\x22,;]{2,})",
    )
    .expect("regex");
    padrao
        .replace_all(texto, |c: &regex::Captures| {
            if c[3].starts_with("{{") || c[3] == *MASCARA {
                c[0].to_string()
            } else {
                format!("{}{}{MASCARA}", &c[1], &c[2])
            }
        })
        .into_owned()
}

// As formas de escrever o segredo: puro, JSON (com e sem \u, uma e duas vezes) e HTML
fn formas(s: &str) -> Vec<String> {
    let mut lista = vec![s.to_string()];
    let json = json_dentro(s, false);
    let ascii = json_dentro(s, true);
    let barra = json.replace('/', "\\/");
    let barra_ascii = ascii.replace('/', "\\/");
    for j in [&json, &ascii, &barra, &barra_ascii] {
        lista.push(j.clone());
        lista.push(json_dentro(j, false));
        lista.push(json_dentro(j, true));
    }
    // \u com hexa maiúsculo também é JSON válido
    lista.push(ascii_maiusculo(&ascii));
    for base in [s.to_string(), json.clone()] {
        lista.push(html(&base, false));
        lista.push(html(&base, true));
    }
    lista.sort_by_key(|x| std::cmp::Reverse(x.len()));
    lista.dedup();
    lista.retain(|x| !x.is_empty());
    lista
}

// O conteúdo da string JSON (sem as aspas); `ascii`: tudo fora do ASCII vira \uXXXX
fn json_dentro(s: &str, ascii: bool) -> String {
    let j = serde_json::to_string(s).unwrap_or_default();
    let mut dentro = j[1..j.len() - 1].to_string();
    // "/" pode vir escapado como \/ (PHP, Python)
    if !ascii {
        return dentro;
    }
    let mut saida = String::new();
    for c in dentro.drain(..) {
        if c.is_ascii() {
            saida.push(c);
        } else {
            let mut buf = [0u16; 2];
            for u in c.encode_utf16(&mut buf) {
                saida.push_str(&format!("\\u{u:04x}"));
            }
        }
    }
    saida
}

// é → é
fn ascii_maiusculo(s: &str) -> String {
    let mut saida = String::new();
    let mut resto = s;
    while let Some(i) = resto.find("\\u") {
        saida.push_str(&resto[..i + 2]);
        let hexa: String = resto[i + 2..].chars().take(4).collect();
        saida.push_str(&hexa.to_ascii_uppercase());
        resto = &resto[i + 2 + hexa.len()..];
    }
    saida.push_str(resto);
    saida
}

// O texto escapado para HTML (`numerico`: &#34; em vez de &quot;)
fn html(s: &str, numerico: bool) -> String {
    let mut saida = String::new();
    for c in s.chars() {
        match (c, numerico) {
            ('&', _) => saida.push_str("&amp;"),
            ('<', _) => saida.push_str("&lt;"),
            ('>', _) => saida.push_str("&gt;"),
            ('"', false) => saida.push_str("&quot;"),
            ('"', true) => saida.push_str("&#34;"),
            ('\'', false) => saida.push_str("&#39;"),
            ('\'', true) => saida.push_str("&#x27;"),
            _ => saida.push(c),
        }
    }
    saida
}

// Troca a agulha onde cada byte pode vir puro, como %XX (qualquer caixa) ou, o espaço, como +
fn trocar_flexivel(texto: &str, agulha: &[u8]) -> String {
    let t = texto.as_bytes();
    let mut saida: Vec<u8> = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        match casar(t, i, agulha) {
            Some(fim) if fim > i => {
                saida.extend_from_slice(MASCARA.as_bytes());
                i = fim;
            }
            _ => {
                saida.push(t[i]);
                i += 1;
            }
        }
    }
    // Só troca blocos inteiros de bytes casados; o resto do texto fica como era
    String::from_utf8(saida).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into())
}

// Onde termina a agulha que começa em `i` (None se não casar); tenta as duas leituras de um
// "%" (o próprio "%" ou o início de %XX), por isso volta atrás quando uma não dá
fn casar(t: &[u8], i: usize, agulha: &[u8]) -> Option<usize> {
    let Some((&b, resto)) = agulha.split_first() else {
        return Some(i);
    };
    if i + 2 < t.len()
        && t[i] == b'%'
        && hexa(t[i + 1], t[i + 2]) == Some(b)
        && let Some(fim) = casar(t, i + 3, resto)
    {
        return Some(fim);
    }
    if i < t.len() && (t[i] == b || (b == b' ' && t[i] == b'+')) {
        return casar(t, i + 1, resto);
    }
    None
}

// O byte de dois dígitos hexadecimais
fn hexa(a: u8, b: u8) -> Option<u8> {
    let d = |c: u8| (c as char).to_digit(16).map(|x| x as u8);
    Some(d(a)? * 16 + d(b)?)
}

// Blocos que parecem base64 (padrão ou url, com ou sem =) e que, decodificados, têm um segredo
fn trocar_base64(texto: &str, segredos: &[&String]) -> String {
    let padrao = regex::Regex::new(r"[A-Za-z0-9+/_\-]{4,}={0,2}").expect("regex");
    padrao
        .replace_all(texto, |c: &regex::Captures| {
            let bloco = &c[0];
            let limpo = bloco.trim_end_matches('=');
            let decodificado = [
                base64::engine::general_purpose::STANDARD_NO_PAD.decode(limpo),
                base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(limpo),
            ]
            .into_iter()
            .flatten()
            .find(|d| {
                segredos
                    .iter()
                    .any(|s| d.windows(s.len()).any(|w| w == s.as_bytes()))
            });
            if decodificado.is_some() {
                MASCARA.to_string()
            } else {
                bloco.to_string()
            }
        })
        .into_owned()
}
// #endregion

// #region Campos com nome de segredo
// Num texto JSON, os valores das chaves com nome de segredo viram ••• (qualquer tamanho e nível);
// texto que não é JSON (ou sem essas chaves) volta igual
pub fn mascarar_campos_json(texto: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Value>(texto) else {
        return mascarar_campos_form(texto);
    };
    if !trocar_campos(&mut v) {
        return texto.to_string();
    }
    if texto.contains('\n') {
        serde_json::to_string_pretty(&v).unwrap_or_default()
    } else {
        serde_json::to_string(&v).unwrap_or_default()
    }
}

// Troca os valores das chaves secretas; diz se trocou algum
fn trocar_campos(v: &mut Value) -> bool {
    let mut trocou = false;
    match v {
        Value::Object(m) => {
            for (k, x) in m.iter_mut() {
                if super::variaveis::nome_secreto(k)
                    && !x.is_null()
                    && !x.is_object()
                    && !x.is_array()
                {
                    *x = Value::String(MASCARA.into());
                    trocou = true;
                } else {
                    trocou |= trocar_campos(x);
                }
            }
        }
        Value::Array(l) => {
            for x in l {
                trocou |= trocar_campos(x);
            }
        }
        _ => {}
    }
    trocou
}

// Corpo form-urlencoded (a=1&senha=x): os valores das chaves secretas viram •••
fn mascarar_campos_form(texto: &str) -> String {
    if !texto.contains('=') || texto.contains(char::is_whitespace) {
        return texto.to_string();
    }
    texto
        .split('&')
        .map(|par| match par.split_once('=') {
            Some((k, _)) if super::variaveis::nome_secreto(k) => format!("{k}={MASCARA}"),
            _ => par.to_string(),
        })
        .collect::<Vec<_>>()
        .join("&")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Todas as formas em que um segredo pode sair num relatório
    fn codificacoes(s: &str) -> Vec<(&'static str, String)> {
        let b64 = |x: &str| base64::engine::general_purpose::STANDARD.encode(x);
        let b64url = |x: &str| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(x);
        let json = serde_json::to_string(s).unwrap();
        let mut url = url::Url::parse("http://h/e").unwrap();
        url.query_pairs_mut().append_pair("q", s);
        let mut url_crua = url::Url::parse("http://h/e").unwrap();
        url_crua.set_query(Some(&format!("q={s}")));
        let tudo: String = s.bytes().map(|b| format!("%{b:02X}")).collect();
        let minusculo: String = s.bytes().map(|b| format!("%{b:02x}")).collect();
        vec![
            ("puro", s.to_string()),
            ("json", json.clone()),
            ("json ascii", format!("\"{}\"", json_dentro(s, true))),
            ("json 2x", serde_json::to_string(&json).unwrap()),
            (
                "json ascii 2x",
                serde_json::to_string(&format!("\"{}\"", json_dentro(s, true))).unwrap(),
            ),
            (
                "form",
                url::form_urlencoded::byte_serialize(s.as_bytes()).collect(),
            ),
            ("url query", url.query().unwrap().to_string()),
            ("url crua", url_crua.query().unwrap_or("").to_string()),
            ("%XX", tudo),
            ("%xx", minusculo),
            ("%20", s.replace(' ', "%20")),
            ("html", html(s, false)),
            ("html num", html(s, true)),
            ("base64", b64(s)),
            ("basic", b64(&format!("usuario:{s}"))),
            ("basic 2", b64(&format!("u:{s}"))),
            ("basic 3", b64(&format!("ab:{s}"))),
            ("base64url", b64url(&format!("x:{s}"))),
        ]
    }

    // Propriedade: 400 segredos aleatórios (unicode, aspas, barras, %, +, espaço) nunca
    // aparecem, em nenhuma codificação, depois da máscara
    #[test]
    fn segredo_aleatorio_nunca_aparece() {
        use rand::Rng;
        let alfabeto: Vec<char> = "abcXYZ019 \"'\\/%+&<>=?#:;,.é漢🙂ñ\u{00a0}-_~!$*()[]{}|^`"
            .chars()
            .collect();
        let mut rng = rand::rng();
        for _ in 0..400 {
            let n = rng.random_range(3..14);
            let s: String = (0..n)
                .map(|_| alfabeto[rng.random_range(0..alfabeto.len())])
                .collect();
            let formas = codificacoes(&s);
            let texto: String = formas.iter().map(|(_, f)| format!(" «{f}» \n")).collect();
            let limpo = mascarar_texto(&texto, &[s.clone()]);
            for (nome, f) in &formas {
                // O pedaço codificado que tem o segredo inteiro não pode sobrar
                assert!(
                    !limpo.contains(f.trim_matches('"')),
                    "segredo {s:?} vazou como {nome} ({f}) em:\n{limpo}"
                );
            }
        }
    }

    // O segredo curto fica fora do texto livre, mas os campos com nome de segredo somem sempre
    #[test]
    fn curto_e_campos() {
        assert_eq!(mascarar_texto("ab xx", &["ab".into()]), "ab xx");
        let corpo = r#"{"usuario":"ana","dados":{"senha":"x","lista":[{"client_secret":"y"}]},"token":"z"}"#;
        let limpo = mascarar_campos_json(corpo);
        assert_eq!(
            limpo,
            r#"{"usuario":"ana","dados":{"senha":"•••","lista":[{"client_secret":"•••"}]},"token":"•••"}"#
        );
        assert_eq!(
            mascarar_campos_form("a=1&password=p&api_key=k"),
            "a=1&password=•••&api_key=•••"
        );
        assert_eq!(mascarar_campos_json("texto livre"), "texto livre");
    }
}
// #endregion
