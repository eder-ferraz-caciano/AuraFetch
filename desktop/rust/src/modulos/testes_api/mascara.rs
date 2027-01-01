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

// #region Máscara da vez
// Os segredos do caso que está sendo avaliado (por thread: suítes em paralelo não se misturam)
thread_local! {
    static ATIVOS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Enquanto viva, `cortar` mascara com estes segredos.
pub struct Guarda(Vec<String>);

// Liga a máscara da vez (devolve a guarda; ao sair, volta a anterior)
pub fn ativar(segredos: &[String]) -> Guarda {
    let anterior = ATIVOS.with(|a| std::mem::replace(&mut *a.borrow_mut(), segredos.to_vec()));
    Guarda(anterior)
}

impl Drop for Guarda {
    // Restaura a máscara de antes
    fn drop(&mut self) {
        let anterior = std::mem::take(&mut self.0);
        ATIVOS.with(|a| *a.borrow_mut() = anterior);
    }
}

// Mascara e SÓ DEPOIS corta: nenhum pedaço de segredo sobra no corte (QA r3)
pub fn cortar(texto: &str, maximo: usize) -> String {
    let limpo = ATIVOS.with(|a| mascarar_texto(&mascarar_campos_json(texto), &a.borrow()));
    crate::compartilhado::texto::encurtar(&limpo, maximo)
}
// #endregion

// #region Texto livre
// O texto com todo segredo (com tamanho mínimo) trocado por •••, em qualquer codificação
pub fn mascarar_texto(texto: &str, segredos: &[String]) -> String {
    let mut t = credenciais(texto);
    // Curto: só o par usuario:SEGREDO em base64 (o Basic inteiro revelaria o segredo)
    let curtos: Vec<&String> = segredos
        .iter()
        .filter(|s| !s.is_empty() && s.len() < MINIMO)
        .collect();
    if !curtos.is_empty() {
        t = trocar_basic_curto(&t, &curtos);
    }
    let validos: Vec<&String> = segredos.iter().filter(|s| s.len() >= MINIMO).collect();
    if validos.is_empty() {
        return t;
    }
    // Os mais longos primeiro (um segredo que contém outro some inteiro)
    let mut ordenados = validos.clone();
    ordenados.sort_by_key(|s| std::cmp::Reverse(s.len()));
    // 1º: as vistas decodificadas (HTML, JSON e URL em qualquer ordem) apontam os trechos
    t = trocar_normalizado(&t, &ordenados);
    // 2º: as formas conhecidas (pega o que a decodificação não alcança, como %XX misturado)
    for s in &ordenados {
        for agulha in formas(s) {
            t = trocar_flexivel(&t, agulha.as_bytes());
        }
    }
    trocar_base64(&t, &ordenados)
}

// #region Vistas decodificadas
/// Quantas camadas de codificação são desfeitas (HTML dentro de JSON dentro de URL…). QA r4:
/// 4 cobre HTML(JSON(HTML)) num campo (a página com JSON embutido) e JSON 3x; acima disso
/// vaza (documentado em docs/testes-api.md).
const PROFUNDIDADE: usize = 4;

/// Um texto decodificado e, para cada byte dele, o trecho [início, fim) no texto original.
struct Vista {
    bytes: Vec<u8>,
    origem: Vec<(usize, usize)>,
}

#[derive(Clone, Copy)]
enum Decodificador {
    Html,
    Json,
    Url,
    UrlMais,
}

// Acha o segredo nas vistas decodificadas e troca o trecho original correspondente por •••
fn trocar_normalizado(texto: &str, segredos: &[&String]) -> String {
    let inicial = Vista {
        bytes: texto.as_bytes().to_vec(),
        origem: (0..texto.len()).map(|i| (i, i + 1)).collect(),
    };
    let mut trechos: Vec<(usize, usize)> = Vec::new();
    let mut fila = vec![(inicial, 0usize)];
    while let Some((vista, nivel)) = fila.pop() {
        for s in segredos {
            marcar(&vista, s.as_bytes(), &mut trechos);
        }
        if nivel == PROFUNDIDADE {
            continue;
        }
        for d in [
            Decodificador::Html,
            Decodificador::Json,
            Decodificador::Url,
            Decodificador::UrlMais,
        ] {
            if let Some(nova) = decodificar(&vista, d) {
                fila.push((nova, nivel + 1));
            }
        }
    }
    if trechos.is_empty() {
        return texto.to_string();
    }
    trechos.sort();
    let mut saida = String::with_capacity(texto.len());
    let mut i = 0;
    let mut k = 0;
    while k < trechos.len() {
        let (mut a, mut b) = trechos[k];
        k += 1;
        while k < trechos.len() && trechos[k].0 <= b {
            b = b.max(trechos[k].1);
            k += 1;
        }
        a = a.max(i);
        while a > 0 && !texto.is_char_boundary(a) {
            a -= 1;
        }
        while b < texto.len() && !texto.is_char_boundary(b) {
            b += 1;
        }
        if a < i {
            continue;
        }
        saida.push_str(&texto[i..a]);
        saida.push_str(MASCARA);
        i = b;
    }
    saida.push_str(&texto[i..]);
    saida
}

// Marca os trechos originais onde a vista contém o segredo
fn marcar(v: &Vista, segredo: &[u8], trechos: &mut Vec<(usize, usize)>) {
    if segredo.is_empty() || v.bytes.len() < segredo.len() {
        return;
    }
    let primeiro = segredo[0];
    let mut i = 0;
    while i + segredo.len() <= v.bytes.len() {
        if v.bytes[i] == primeiro && &v.bytes[i..i + segredo.len()] == segredo {
            trechos.push((v.origem[i].0, v.origem[i + segredo.len() - 1].1));
            i += segredo.len();
        } else {
            i += 1;
        }
    }
}

// Desfaz uma camada; None quando nada muda (poda a busca)
fn decodificar(v: &Vista, d: Decodificador) -> Option<Vista> {
    let b = &v.bytes;
    let gatilho = match d {
        Decodificador::Html => b"&".as_slice(),
        Decodificador::Json => b"\\".as_slice(),
        Decodificador::Url => b"%".as_slice(),
        Decodificador::UrlMais => b"+".as_slice(),
    };
    if !b.contains(&gatilho[0]) {
        return None;
    }
    let mut nova = Vista {
        bytes: Vec::with_capacity(b.len()),
        origem: Vec::with_capacity(b.len()),
    };
    let mut mudou = false;
    let mut i = 0;
    while i < b.len() {
        let lido = match d {
            Decodificador::Html => entidade(&b[i..]),
            Decodificador::Json => escape_json(&b[i..]),
            Decodificador::Url | Decodificador::UrlMais => {
                if b[i] == b'%' && i + 2 < b.len() {
                    hexa(b[i + 1], b[i + 2]).map(|x| (vec![x], 3))
                } else if matches!(d, Decodificador::UrlMais) && b[i] == b'+' {
                    Some((vec![b' '], 1))
                } else {
                    None
                }
            }
        };
        match lido {
            Some((saida, usados)) => {
                let span = (v.origem[i].0, v.origem[i + usados - 1].1);
                for x in saida {
                    nova.bytes.push(x);
                    nova.origem.push(span);
                }
                i += usados;
                mudou = true;
            }
            None => {
                nova.bytes.push(b[i]);
                nova.origem.push(v.origem[i]);
                i += 1;
            }
        }
    }
    mudou.then_some(nova)
}

// Uma entidade HTML no começo (&quot; &#34; &#x22; …): os bytes UTF-8 e quantos bytes leu
fn entidade(b: &[u8]) -> Option<(Vec<u8>, usize)> {
    if b.first() != Some(&b'&') {
        return None;
    }
    let fim = b.iter().take(12).position(|&c| c == b';')?;
    let nome = std::str::from_utf8(&b[1..fim]).ok()?;
    let c = match nome {
        "quot" => '"',
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        n if n.starts_with("#x") || n.starts_with("#X") => {
            char::from_u32(u32::from_str_radix(&n[2..], 16).ok()?)?
        }
        n if n.starts_with('#') => char::from_u32(n[1..].parse().ok()?)?,
        _ => return None,
    };
    Some((c.to_string().into_bytes(), fim + 1))
}

// Um escape JSON no começo (\" \\ \/ \n \uXXXX com par substituto): os bytes e quantos leu
fn escape_json(b: &[u8]) -> Option<(Vec<u8>, usize)> {
    if b.first() != Some(&b'\\') || b.len() < 2 {
        return None;
    }
    let simples = |c: char| Some((c.to_string().into_bytes(), 2));
    match b[1] {
        b'"' => simples('"'),
        b'\\' => simples('\\'),
        b'/' => simples('/'),
        b'n' => simples('\n'),
        b't' => simples('\t'),
        b'r' => simples('\r'),
        b'b' => simples('\u{8}'),
        b'f' => simples('\u{c}'),
        b'u' if b.len() >= 6 => {
            let um = u16::from_str_radix(std::str::from_utf8(&b[2..6]).ok()?, 16).ok()?;
            if (0xD800..0xDC00).contains(&um) && b.len() >= 12 && &b[6..8] == b"\\u" {
                let dois = u16::from_str_radix(std::str::from_utf8(&b[8..12]).ok()?, 16).ok()?;
                let c = char::decode_utf16([um, dois]).next()?.ok()?;
                return Some((c.to_string().into_bytes(), 12));
            }
            let c = char::from_u32(um as u32)?;
            Some((c.to_string().into_bytes(), 6))
        }
        _ => None,
    }
}
// #endregion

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

// Blocos base64 que decodificam para "algo:SEGREDO" (o Basic) com um segredo curto
fn trocar_basic_curto(texto: &str, curtos: &[&String]) -> String {
    let padrao = regex::Regex::new(r"[A-Za-z0-9+/_\-]{4,}={0,2}").expect("regex");
    padrao
        .replace_all(texto, |c: &regex::Captures| {
            let limpo = c[0].trim_end_matches('=');
            let par = [
                base64::engine::general_purpose::STANDARD_NO_PAD.decode(limpo),
                base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(limpo),
            ]
            .into_iter()
            .flatten()
            .filter_map(|d| String::from_utf8(d).ok())
            .find(|d| {
                d.split_once(':')
                    .is_some_and(|(_, senha)| curtos.iter().any(|s| senha == s.as_str()))
            });
            if par.is_some() {
                MASCARA.to_string()
            } else {
                c[0].to_string()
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

// O JSON pronto para um arquivo versionado: chaves com nome de segredo e segredos em uso viram •••
pub fn mascarar_json(v: &Value, segredos: &[String]) -> Value {
    fn textos(v: &mut Value, segredos: &[String]) {
        match v {
            Value::String(t) => *t = mascarar_texto(t, segredos),
            Value::Number(n) => {
                let t = n.to_string();
                if mascarar_texto(&t, segredos) != t {
                    *v = Value::String(MASCARA.into());
                }
            }
            Value::Array(l) => l.iter_mut().for_each(|x| textos(x, segredos)),
            Value::Object(m) => m.values_mut().for_each(|x| textos(x, segredos)),
            _ => {}
        }
    }
    let mut limpo = v.clone();
    trocar_campos(&mut limpo);
    textos(&mut limpo, segredos);
    limpo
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
            // QA r3: html.escape do Python, só as aspas, HTML→JSON e JSON→HTML
            (
                "html python",
                s.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;")
                    .replace('\'', "&#x27;"),
            ),
            ("só aspas", s.replace('"', "&#34;")),
            (
                "json de html",
                serde_json::to_string(&html(s, false)).unwrap(),
            ),
            ("html de json", html(&json, false)),
            // QA r4: quatro camadas (JSON 3x num campo e HTML(JSON(HTML)) num campo)
            (
                "json 3x num campo",
                serde_json::to_string(&serde_json::json!({ "c": serde_json::to_string(&serde_json::to_string(&json).unwrap()).unwrap() })).unwrap(),
            ),
            (
                "html(json(html)) num campo",
                html(&serde_json::to_string(&serde_json::json!({ "c": html(s, false) })).unwrap(), false),
            ),
            (
                "html hexa",
                s.chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() {
                            c.to_string()
                        } else {
                            format!("&#x{:X};", c as u32)
                        }
                    })
                    .collect(),
            ),
            (
                "url de json",
                url::form_urlencoded::byte_serialize(json.as_bytes()).collect(),
            ),
            (
                "json de url",
                serde_json::to_string(&url.query().unwrap()).unwrap(),
            ),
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
        // Os segredos que já acharam falha (aspas na ponta) rodam sempre, antes dos aleatórios
        let fixos = ["\"\"{", "\"\"\"", "{\"\"", "\"a\"", "\"\"}x"].map(String::from);
        let aleatorios = (0..400).map(|_| {
            let n = rng.random_range(3..14);
            (0..n)
                .map(|_| alfabeto[rng.random_range(0..alfabeto.len())])
                .collect::<String>()
        });
        for s in fixos.into_iter().chain(aleatorios) {
            let formas = codificacoes(&s);
            let texto: String = formas.iter().map(|(_, f)| format!(" «{f}» \n")).collect();
            let limpo = mascarar_texto(&texto, &[s.clone()]);
            for (nome, f) in &formas {
                // O pedaço codificado que tem o segredo inteiro não pode sobrar. Só o par de
                // aspas de fora de um texto JSON sai (na forma pura, nada sai) (o trim_matches tirava todas: "\"\"{"
                // virava "{", que aparece legítimo nas formas com objeto JSON — o falso
                // positivo intermitente da r5)
                let json = nome.contains("json") && !nome.contains("num campo");
                let miolo = f
                    .strip_prefix('"')
                    .and_then(|x| x.strip_suffix('"'))
                    .filter(|x| json && !x.is_empty())
                    .unwrap_or(f);
                assert!(
                    !limpo.contains(miolo),
                    "segredo {s:?} vazou como {nome} ({f}) em:\n{limpo}"
                );
            }
        }
    }

    // QA r3 (C1): mascarar vem antes do corte; o corte de qualquer tamanho é um prefixo do
    // texto já mascarado, com o segredo atravessando valores longos
    #[test]
    fn corte_depois_da_mascara() {
        use rand::Rng;
        let alfabeto: Vec<char> = "abc019 \"'\\/%+&<é🦀".chars().collect();
        let mut rng = rand::rng();
        for _ in 0..120 {
            let n = rng.random_range(3..12);
            let s: String = (0..n)
                .map(|_| alfabeto[rng.random_range(0..alfabeto.len())])
                .collect();
            let mut texto = "z".repeat(rng.random_range(0..400));
            for (_, f) in codificacoes(&s) {
                texto.push_str(&format!(" {f} "));
                texto.push_str(&"y".repeat(rng.random_range(0..50)));
            }
            let _g = ativar(&[s.clone()]);
            let inteiro = mascarar_texto(&texto, &[s.clone()]);
            for maximo in [5, 37, 120, 300, 711, 5000] {
                let cortado = cortar(&texto, maximo);
                let base = cortado.split("… (").next().unwrap();
                assert!(
                    inteiro.starts_with(base),
                    "corte fora do texto mascarado ({maximo}): {cortado}"
                );
            }
        }
    }

    // O segredo curto fica fora do texto livre, mas os campos com nome de segredo somem sempre
    #[test]
    fn curto_e_campos() {
        assert_eq!(mascarar_texto("ab xx", &["ab".into()]), "ab xx");
        // QA r3: o Basic de usuario:Q7 some mesmo com o segredo curto
        let basic = base64::engine::general_purpose::STANDARD.encode("usuario:Q7");
        assert_eq!(
            mascarar_texto(&format!("{{\"x\":\"{basic}\"}}"), &["Q7".into()]),
            "{\"x\":\"•••\"}"
        );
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
