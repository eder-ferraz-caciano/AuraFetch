//! Ocultar segredos e limpar texto de fora (o que o assistente lê e o que vai para o registro).

// #region Limpeza
// Tira controles e marcas de direção (U+202E e parecidas), que fariam um texto parecer outro
pub fn sem_controles(texto: &str) -> String {
    texto
        .chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .filter(|c| !crate::compartilhado::confusos::invisivel(*c))
        .collect()
}

// Corta num limite de caracteres, já limpo
pub fn cortar(texto: &str, max: usize) -> String {
    let t = sem_controles(texto);
    if t.chars().count() <= max {
        return t;
    }
    // Corta antes da palavra partida: um pedaço de token nunca sai
    let mut corte: String = t.chars().take(max).collect();
    if let Some(p) = corte.rfind(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';' | '&' | '=' | ':' | '<' | '>' | '}' | ']')) {
        corte.truncate(p + 1);
    } else {
        corte.clear();
    }
    format!("{corte}…")
}
// #endregion

// #region Negar por padrão
// Cada nome inofensivo tem uma regra POSITIVA para o valor: o que não casar sai [oculto].
// Nome sem regra não está na lista (o valor nunca aparece).
#[derive(Clone, Copy)]
enum Regra {
    /// Só dígitos, até 6 (page, limit...).
    Numero,
    /// Lista de identificadores (letras e _, até 2 dígitos no fim) ou tag de idioma, com :asc/:desc.
    Palavra,
    /// Tipo MIME conhecido, com charset conhecido, q, e boundary sempre oculto.
    Mime,
    /// Só a primeira codificação conhecida (gzip, br...).
    Codificacao,
    /// Só o primeiro produto/versão (curl/8.5) ou nada.
    Agente,
}

// A regra do nome (o nome tem de ser o ASCII exato, sem diferença de maiúsculas)
fn regra(nome: &str) -> Option<Regra> {
    if !nome.bytes().all(|b| b.is_ascii_graphic()) {
        return None;
    }
    match nome.to_ascii_lowercase().as_str() {
        "page" | "pagina" | "limit" | "limite" | "offset" | "per_page" | "page_size" => Some(Regra::Numero),
        "sort" | "order" | "fields" | "lang" | "format" => Some(Regra::Palavra),
        "content-type" | "accept" => Some(Regra::Mime),
        "accept-encoding" => Some(Regra::Codificacao),
        "user-agent" => Some(Regra::Agente),
        _ => None,
    }
}

// O nome tem regra (é inofensivo)?
pub fn nome_permitido(nome: &str) -> bool {
    regra(nome).is_some()
}


// Começa com prefixo de token conhecido (ghp_, sk_live_, xoxb-...)?
fn com_prefixo(v: &str) -> bool {
    let baixo = v.to_ascii_lowercase();
    PREFIXOS.iter().any(|p| baixo.starts_with(&p.to_ascii_lowercase()))
}

// Identificador de campo: letras e _, com até 2 dígitos no fim (nome, created_at, v2)
fn identificador(v: &str) -> bool {
    let letras = v.trim_end_matches(|c: char| c.is_ascii_digit());
    !letras.is_empty()
        && v.len() - letras.len() <= 2
        && v.len() <= 30
        && letras.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_')
        && !com_prefixo(v)
}

// Tag de idioma: pt, pt-BR, en_US, zh-Hant
fn idioma(v: &str) -> bool {
    let mut partes = v.split(['-', '_']);
    let primeira = partes.next().unwrap_or("");
    (2..=3).contains(&primeira.len())
        && primeira.bytes().all(|b| b.is_ascii_alphabetic())
        && partes.all(|p| (2..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
        && v.split(['-', '_']).count() <= 3
}

// Um item MIME conhecido; devolve como pode aparecer (boundary sempre oculto)
fn mime(item: &str) -> Option<String> {
    let mut partes = item.split(';');
    let (tipo, sub) = partes.next()?.trim().split_once('/')?;
    let tipo_ok = ["application", "text", "image", "audio", "video", "multipart", "font", "model", "message", "*"].contains(&tipo.to_ascii_lowercase().as_str());
    let digitos = sub.bytes().filter(u8::is_ascii_digit).count();
    let sub_ok = sub == "*"
        || (!sub.is_empty()
            && sub.len() <= 40
            && sub.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
            && sub.as_bytes()[0].is_ascii_alphabetic()
            && digitos <= 2
            && sub.split(['.', '+', '-']).all(|p| p.len() <= 20)
            && !com_prefixo(sub));
    if !tipo_ok || !sub_ok {
        return None;
    }
    let mut saida = format!("{tipo}/{sub}");
    let mut vistos: Vec<String> = Vec::new();
    for p in partes {
        let (k, v) = p.trim().split_once('=')?;
        let k = k.trim().to_ascii_lowercase();
        if vistos.contains(&k) {
            return None;
        }
        vistos.push(k.clone());
        let v = v.trim();
        let mostrar = match k.as_str() {
            "charset" if ["utf-8", "utf8", "iso-8859-1", "us-ascii", "windows-1252", "utf-16", "latin1"].contains(&v.to_ascii_lowercase().as_str()) => v.to_string(),
            "boundary" => OCULTO.to_string(),
            "q" if v == "0" || v == "1" || (v.len() <= 5 && (v.starts_with("0.") || v.starts_with("1.")) && v[2..].bytes().all(|b| b.is_ascii_digit())) => v.to_string(),
            _ => return None,
        };
        saida.push_str(&format!("; {k}={mostrar}"));
    }
    Some(saida)
}

// Aplica a regra do nome: Some(o que pode aparecer) ou None ([oculto]); com % sempre None
fn aplicar(nome: &str, valor: &str) -> Option<String> {
    if valor.contains('%') || ocultar(valor) != valor {
        return None;
    }
    let v = valor.trim();
    match regra(nome)? {
        Regra::Numero => (!v.is_empty() && v.len() <= 6 && v.bytes().all(|b| b.is_ascii_digit())).then(|| v.to_string()),
        Regra::Palavra => {
            let itens: Vec<&str> = v.split(',').collect();
            let ok = !v.is_empty()
                && v.len() <= 40
                && itens.len() <= 8
                && itens.iter().all(|i| {
                    let i = i.trim().trim_start_matches('-');
                    let (campo, sentido) = i.split_once(':').unwrap_or((i, "asc"));
                    !com_prefixo(campo) && (identificador(campo) || idioma(campo)) && ["asc", "desc"].contains(&sentido.to_ascii_lowercase().as_str())
                });
            ok.then(|| v.to_string())
        }
        Regra::Mime => {
            let itens: Option<Vec<String>> = v.split(',').map(mime).collect();
            itens.filter(|i| i.len() <= 10).map(|i| i.join(", "))
        }
        Regra::Codificacao => {
            let primeiro = v.split([',', ';', ' ']).next().unwrap_or("").to_ascii_lowercase();
            ["gzip", "deflate", "br", "zstd", "identity", "compress", "*"].contains(&primeiro.as_str()).then_some(primeiro)
        }
        Regra::Agente => {
            let primeiro = v.split(' ').next().unwrap_or("");
            let (produto, versao) = primeiro.split_once('/').unwrap_or((primeiro, ""));
            let ok = !produto.is_empty()
                && produto.len() <= 30
                && produto.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-' || b == b'.')
                && !com_prefixo(produto)
                && !ESQUEMAS.contains(&produto.to_ascii_lowercase().as_str())
                && (versao.is_empty() || (versao.len() <= 15 && versao.as_bytes()[0].is_ascii_digit() && versao.bytes().all(|b| b.is_ascii_digit() || b == b'.')));
            ok.then(|| primeiro.to_string())
        }
    }
}

// O valor de um par estruturado: só o que casar com a regra do nome; o resto, [oculto]
pub fn valor_estruturado(nome: &str, valor: &str, _max: usize) -> String {
    if valor.is_empty() {
        return String::new();
    }
    aplicar(nome, valor).unwrap_or_else(|| OCULTO.to_string())
}

/// O que aparece no lugar de uma URL que não deu para montar com segurança.
pub const URL_OCULTA: &str = "[url oculta]";

// Nome de variável {{x}} que pode aparecer
fn variavel_ok(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 40
        && nome.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'$'))
        && !segmento_secreto(nome)
        && ocultar(nome) == nome
}

// Segmento do caminho com cara de segredo (base64/hex com mais de 20 caracteres)
fn segmento_secreto(seg: &str) -> bool {
    seg.len() > 20 && seg.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'=' | b'+' | b'.' | b'~' | b'%'))
}

// Segmento com percent: só se, decodificado, for simples (letras, dígitos, - _ . ~ e espaço)
fn segmento_codificado_ok(seg: &str) -> bool {
    if !seg.contains('%') {
        return true;
    }
    let decodificado = url::form_urlencoded::parse(format!("x={seg}").as_bytes()).next().map(|(_, v)| v.to_string()).unwrap_or_default();
    decodificado.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~' | ' '))
        && ocultar(&decodificado) == decodificado
        && !com_prefixo(&decodificado)
        && !decodificado.split(' ').any(|p| rotulo_secreto(&p.to_ascii_lowercase()))
}

// A URL exibida, montada do parse (negar por padrão): esquema://host[:porta]/caminho e só os
// parâmetros permitidos com valor; usuário, senha e fragmento nunca; na dúvida, [url oculta]
pub fn url_segura(url: &str, max: usize) -> String {
    let bruta = url.trim();
    if bruta.contains('\\') {
        return URL_OCULTA.into();
    }
    // Começo com {{variavel}} (ex.: {{base}}/itens): a variável fica, o resto é montado igual
    let (prefixo, alvo) = match bruta.strip_prefix("{{").and_then(|r| r.split_once("}}")) {
        Some((nome, resto)) if variavel_ok(nome) && (resto.is_empty() || resto.starts_with(['/', '?'])) => {
            (format!("{{{{{nome}}}}}"), format!("http://variavel.invalid{resto}"))
        }
        Some(_) => return URL_OCULTA.into(),
        None => (String::new(), bruta.to_string()),
    };
    let Ok(u) = url::Url::parse(&alvo) else { return URL_OCULTA.into() };
    if !matches!(u.scheme(), "http" | "https" | "ws" | "wss") {
        return URL_OCULTA.into();
    }
    let Some(host) = u.host_str() else { return URL_OCULTA.into() };
    let mut saida = if prefixo.is_empty() {
        let porta = u.port().map(|p| format!(":{p}")).unwrap_or_default();
        format!("{}://{host}{porta}", u.scheme())
    } else {
        prefixo
    };
    // Caminho: segmento com cara de segredo vira [oculto]; {{var}} válida volta a aparecer
    for seg in u.path_segments().into_iter().flatten() {
        // Segmento vazio depois de / ou do caminho só "/" que o parse pôs em {{base}}
        if seg.is_empty() && (saida.ends_with('/') || (saida.ends_with("}}") && u.path() == "/")) {
            continue;
        }
        let decodificado = seg.replace("%7B%7B", "{{").replace("%7D%7D", "}}");
        // Parâmetro de caminho (;jsessionid=...): some depois do ;
        let (seg, tem_parametro) = match seg.split_once(';') {
            Some((a, _)) => (a, true),
            None => (seg, false),
        };
        let decodificado = decodificado.split(';').next().unwrap_or("").to_string();
        let mut mostrar = match decodificado.strip_prefix("{{").and_then(|r| r.strip_suffix("}}")) {
            Some(nome) if variavel_ok(nome) => decodificado.clone(),
            Some(_) => OCULTO.to_string(),
            None if segmento_secreto(seg) || ocultar(seg) != seg || !segmento_codificado_ok(seg) || com_prefixo(seg) => OCULTO.to_string(),
            None => seg.to_string(),
        };
        if tem_parametro {
            mostrar.push(';');
            mostrar.push_str(OCULTO);
        }
        saida.push('/');
        saida.push_str(&mostrar);
    }
    if u.path() == "/" && !saida.ends_with('/') && u.query().is_none() && !saida.ends_with("}}") {
        saida.push('/');
    }
    // Query: o nome cru (como está na URL) decide; fora da lista, nome=[oculto]
    if let Some(q) = u.query().filter(|q| !q.is_empty()) {
        let mut vistos: Vec<String> = Vec::new();
        let partes: Vec<String> = q
            .split(['&', ';'])
            .filter(|p| !p.is_empty())
            .map(|p| match p.split_once('=') {
                // Só a primeira vez de cada nome permitido mostra o valor
                Some((k, v)) if {
                    // A primeira ocorrência do nome decide, mostrando ou não
                    let primeira = !vistos.contains(&k.to_ascii_lowercase());
                    vistos.push(k.to_ascii_lowercase());
                    primeira && aplicar(k, v).is_some_and(|x| x == v)
                } => format!("{k}={v}"),
                Some((k, _)) if !k.is_empty() && k.len() <= 40 && k.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'[' | b']')) => format!("{k}={OCULTO}"),
                None if nome_permitido(p) => p.to_string(),
                _ => OCULTO.to_string(),
            })
            .collect();
        saida.push('?');
        saida.push_str(&partes.join("&"));
    }
    // Conferência final: nada de @ (de qualquer largura), barra invertida ou controle
    if saida.chars().any(|c| matches!(c, '@' | '＠' | '﹫' | '\\') || c.is_control() || crate::compartilhado::confusos::invisivel(c)) {
        return URL_OCULTA.into();
    }
    if saida.chars().count() > max {
        return format!("{}…", saida.chars().take(max).collect::<String>().rsplit_once(['/', '&', '?']).map_or("", |(a, _)| a));
    }
    saida
}

// Um JSON só com a forma: chaves ficam, todo valor de texto ou número vira [oculto]
pub fn json_so_forma(v: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Array(a) => Value::Array(a.iter().map(json_so_forma).collect()),
        Value::Object(m) => Value::Object(
            m.iter()
                .map(|(k, x)| {
                    let valor = match x {
                        Value::Number(n) if aplicar(k, &n.to_string()).is_some() => Value::Number(n.clone()),
                        Value::String(s) => match aplicar(k, s) {
                            Some(v) => Value::String(v),
                            None => Value::String(OCULTO.into()),
                        },
                        _ => json_so_forma(x),
                    };
                    (cortar(&ocultar(k), 120), valor)
                })
                .collect(),
        ),
        Value::String(_) | Value::Number(_) => Value::String(OCULTO.into()),
        outro => outro.clone(),
    }
}
// #endregion

// #region Segredos
/// O que aparece no lugar de um segredo.
pub const OCULTO: &str = "[oculto]";

// Palavras que, antes de "=", ":" ou de uma tag XML, marcam um valor secreto
const ROTULOS: &[&str] = &[
    "token", "access_token", "refresh_token", "id_token", "senha", "password", "passwd", "pwd", "pass", "secret",
    "client_secret", "apikey", "api_key", "api-key", "x-api-key", "key", "chave", "auth", "session", "sessao",
    "session_id", "sessionid", "sid", "sig", "signature", "code", "otp", "pin", "cvv", "cvc", "credential",
    "credentials", "private_key", "jwt", "cookie",
];

// Rótulos curtos que só valem sozinhos (zip_code e country_code não são segredo)
const SO_EXATOS: &[&str] = &["code", "pin", "sig", "sid", "pass", "key", "session", "otp", "auth"];

// Pedaços que marcam segredo em qualquer parte do nome
const PEDACOS: &[&str] = &[
    "password", "passwd", "pass_word", "secret", "token", "senha", "apikey", "api_key", "api-key", "private",
    "csrf", "xsrf", "credential", "signature", "assinatura", "cookie", "authorization", "session_id", "sessionid",
    "ssn", "cvv", "cvc", "cartao", "card_number", "cardnumber", "passphrase", "sessid", "access_key", "segredo",
    "mfa", "totp", "senhas", "secrets",
];

// O nome (já dobrado) é de segredo?
fn rotulo_secreto(p: &str) -> bool {
    let p = p.replace('-', "_");
    let segmentos: Vec<&str> = p.split(['_', '.', ' ']).filter(|s| !s.is_empty()).collect();
    let junto = p.replace('_', "");
    PEDACOS.iter().any(|x| {
        let x = x.replace(['-', '_'], "");
        let plural = format!("{x}s");
        segmentos.iter().any(|s| *s == x || *s == plural || s.ends_with(&x) || s.ends_with(&plural))
            || (x.len() >= 8 && junto.contains(&x))
    })
        || ROTULOS.iter().any(|r| {
            let r = r.replace('-', "_");
            p == r || (!SO_EXATOS.contains(&r.as_str()) && (p.ends_with(&format!("_{r}")) || p.starts_with(&format!("{r}_"))))
        })
        || ["auth_code", "oauth_code", "x_api_key", "x_auth", "x_key", "client_key"].contains(&p.as_str())
}

// Palavras que, seguidas de espaço, trazem o segredo (Authorization em texto livre)
const ESQUEMAS: &[&str] = &["bearer", "basic", "digest"];

// Prefixos de tokens conhecidos (somem mesmo sem rótulo)
const PREFIXOS: &[&str] = &[
    "hf_", "glc_", "dop_v1_", "sq0atp-", "SG.", "ghp_", "gho_", "ghu_", "ghs_", "github_pat_", "glpat-", "glsa_", "xoxb-", "xoxp-", "xoxa-", "xapp-", "sk-",
    "sk_live_", "sk_test_", "rk_live_", "rk_test_", "whsec_", "shpat_", "npm_", "pypi-", "AKIA", "ASIA", "AIza",
    "ya29.", "eyJ",
];

// Tira invisíveis e marcas de direção (mantém a quebra de linha)
fn sem_invisiveis(t: &str) -> String {
    t.chars()
        .map(|c| if c != '\n' && c.is_whitespace() { ' ' } else { c })
        .filter(|c| *c == '\n' || !(c.is_control() || crate::compartilhado::confusos::invisivel(*c)))
        .collect()
}

// %6F → o (para achar o rótulo escrito em percent)
fn sem_percent(p: &str) -> String {
    let b = p.as_bytes();
    let mut saida = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() {
            let h = |x: u8| (x as char).to_digit(16).unwrap_or(0) as u8;
            saida.push(h(b[i + 1]) * 16 + h(b[i + 2]));
            i += 3;
            continue;
        }
        saida.push(b[i]);
        i += 1;
    }
    crate::compartilhado::confusos::dobrar(&String::from_utf8_lossy(&saida))
}

// Oculta os segredos de um texto: valor depois de rótulo, Authorization/Cookie até o fim da
// linha, senha em URL e tokens com prefixo conhecido
pub fn ocultar(texto: &str) -> String {
    // JSON inteiro: pela estrutura (chave de segredo perde o valor, de qualquer tipo)
    let aparado = texto.trim_start();
    if (aparado.starts_with('{') || aparado.starts_with('['))
        && let Ok(v) = serde_json::from_str::<serde_json::Value>(texto)
    {
        return ocultar_json(&v).to_string();
    }
    let texto = sem_pem(&sem_invisiveis(texto));
    let linhas: Vec<String> = texto.split('\n').map(linha_de_header).collect();
    let t = senha_de_url(&linhas.join("\n"));
    numeros_sensiveis(&tokens_conhecidos(&depois_de_rotulo(&t)))
}

// Chave privada PEM: some o bloco inteiro
fn sem_pem(t: &str) -> String {
    let mut saida = String::new();
    let mut resto = t;
    while let Some(p) = resto.find("-----BEGIN ") {
        saida.push_str(&resto[..p]);
        let depois = &resto[p..];
        match depois.find("-----END ").and_then(|e| depois[e + 9..].find("-----").map(|f| e + 9 + f + 5)) {
            Some(fim) => {
                saida.push_str(OCULTO);
                resto = &depois[fim..];
            }
            None => {
                saida.push_str(OCULTO);
                resto = "";
            }
        }
    }
    saida.push_str(resto);
    saida
}

// Uma linha que É um header Authorization/Cookie: o valor some (fica o esquema)
fn linha_de_header(linha: &str) -> String {
    let baixa = linha.to_lowercase();
    // Linha de header Authorization/Cookie: fica o esquema (Basic, Bearer), o resto some
    let inicio_linha = baixa.trim_start_matches([' ', '"', '\'']);
    let deslocamento = baixa.len() - inicio_linha.len();
    if baixa.len() == linha.len() {
        for cab in ["proxy-authorization", "authorization", "set-cookie", "cookie"] {
            let dobrado = crate::compartilhado::confusos::dobrar(inicio_linha.split([':', '=']).next().unwrap_or(""));
            if dobrado.trim_matches(['"', '\'', ' ']) == cab {
                let p = deslocamento + inicio_linha.find([':', '=']).unwrap_or(0) - cab.len().min(inicio_linha.find([':', '=']).unwrap_or(0));
                let depois = &linha[p + cab.len()..];
                let sep = depois.find([':', '=']).filter(|s| depois[..*s].trim_matches(['"', '\'', ' ', '\\']).is_empty());
                if let Some(s) = sep {
                    let inicio = p + cab.len() + s + 1;
                    let valor = linha[inicio..].trim_start_matches([' ', '"', '\'', '\\']);
                    let esquema = valor
                        .split_whitespace()
                        .next()
                        .filter(|e| ESQUEMAS.contains(&e.to_lowercase().as_str()))
                        .map(|e| format!("{e} "))
                        .unwrap_or_default();
                    // Só o esquema (ou nada) nesta linha: o token está na próxima, e a regra do rótulo cuida
                    if valor.trim().is_empty() || ESQUEMAS.contains(&valor.trim().to_lowercase().as_str()) {
                        return linha.to_string();
                    }
                    return format!("{} {esquema}{OCULTO}", linha[..inicio].trim_end());
                }
            }
        }
    }
    linha.to_string()
}

// https://usuario:senha@host → https://usuario:[oculto]@host
fn senha_de_url(t: &str) -> String {
    let mut saida = String::new();
    let mut resto = t;
    while let Some(p) = resto.find("://") {
        saida.push_str(&resto[..p + 3]);
        let depois = &resto[p + 3..];
        let fim = depois.find(['/', ' ', '"', '\'', '?', '#']).unwrap_or(depois.len());
        let autoridade = &depois[..fim];
        match autoridade.rsplit_once('@') {
            Some((cred, host)) if cred.contains(':') => {
                let usuario = cred.split(':').next().unwrap_or("");
                saida.push_str(&format!("{usuario}:{OCULTO}@{host}"));
            }
            _ => saida.push_str(autoridade),
        }
        resto = &depois[fim..];
    }
    saida.push_str(resto);
    saida
}

// Caractere de palavra (rótulo)
fn de_palavra(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '%' | '.')
}

// Fim de um valor
fn fim_de_valor(c: char) -> bool {
    matches!(c, ' ' | '\n' | '"' | '\'' | '&' | ',' | ';' | '}' | ']' | '<' | ')' | '\\')
}

// "token = X", "senha: X", "?api_key=X", "<password>X", "senha é X", "Bearer X": o valor vira [oculto]
fn depois_de_rotulo(t: &str) -> String {
    let chars: Vec<char> = t.chars().collect();
    let mut saida = String::new();
    let mut i = 0;
    while i < chars.len() {
        if de_palavra(chars[i]) && chars[i] != '.' && (i == 0 || !de_palavra(chars[i - 1])) {
            let mut j = i;
            while j < chars.len() && de_palavra(chars[j]) {
                j += 1;
            }
            let bruta: String = chars[i..j].iter().collect();
            let palavra = sem_percent(bruta.trim_end_matches('.'));
            saida.push_str(&bruta);
            let rotulo = rotulo_secreto(&palavra);
            let esquema = ESQUEMAS.contains(&palavra.as_str());
            if rotulo || esquema {
                let mut k = j;
                while k < chars.len() && matches!(chars[k], ' ' | '"' | '\'' | '\\' | '\n') {
                    k += 1;
                }
                let mut achou = false;
                let mut sep = ' ';
                if rotulo && k < chars.len() && matches!(chars[k], '=' | ':' | '>') {
                    sep = chars[k];
                    k += 1;
                    achou = true;
                } else if rotulo {
                    // "senha é X", "password is X"
                    let resto: String = chars[k..].iter().take(4).collect::<String>().to_lowercase();
                    for w in ["é", "e", "is", "eh"] {
                        let depois: String = resto.chars().skip(w.chars().count()).take(1).collect();
                        if resto.starts_with(w) && matches!(depois.as_str(), " " | "\n" | ":" | "-" | "=" | "—" | "–") {
                            k += w.chars().count();
                            // "senha é: X", "senha é - X", "senha é — X"
                            while k < chars.len() && matches!(chars[k], ' ' | '\n' | ':' | '-' | '=' | '—' | '–' | '‒' | '―') {
                                k += 1;
                            }
                            achou = true;
                            break;
                        }
                    }
                } else if esquema && k > j && matches!(chars[j], ' ' | '\n') {
                    achou = true;
                }
                // Authorization/Cookie no meio do texto: some tudo até o fim da linha
                let cabecalho = palavra.ends_with("authorization") || palavra.ends_with("cookie");
                if achou && cabecalho && sep == ':' {
                    let mut f = k;
                    while f < chars.len() && matches!(chars[f], ' ' | '\n') {
                        f += 1;
                    }
                    let mut fim = f;
                    while fim < chars.len() && chars[fim] != '\n' {
                        fim += 1;
                    }
                    // Só o esquema na linha ("Bearer" e o token embaixo): leva a próxima também
                    let so_esquema: String = chars[f..fim].iter().collect::<String>().trim().to_lowercase();
                    if ESQUEMAS.contains(&so_esquema.as_str()) && fim < chars.len() {
                        fim += 1;
                        while fim < chars.len() && chars[fim] != '\n' {
                            fim += 1;
                        }
                    }
                    if fim > f {
                        saida.extend(&chars[j..f]);
                        // Fica o esquema (Basic, Bearer), se houver
                        let primeira: String = chars[f..fim].iter().take_while(|c| **c != ' ' && **c != '\n').collect();
                        if ESQUEMAS.contains(&primeira.to_lowercase().as_str()) && primeira.len() < fim - f {
                            saida.push_str(&primeira);
                            saida.push(' ');
                        }
                        saida.push_str(OCULTO);
                        i = fim;
                        continue;
                    }
                }
                if achou {
                    while k < chars.len() && matches!(chars[k], ' ' | '"' | '\'' | '\\' | '\n') {
                        k += 1;
                    }
                    let mut f = k;
                    while f < chars.len() && !fim_de_valor(chars[f]) {
                        f += 1;
                    }
                    // "Authorization: Basic X" no meio do texto: some o esquema e a credencial
                    let valor: String = chars[k..f].iter().collect::<String>().to_lowercase();
                    if rotulo && ESQUEMAS.contains(&valor.as_str()) {
                        let mut g = f;
                        while g < chars.len() && matches!(chars[g], ' ' | '\n') {
                            g += 1;
                        }
                        let mut h = g;
                        while h < chars.len() && !fim_de_valor(chars[h]) {
                            h += 1;
                        }
                        if h > g {
                            saida.extend(&chars[j..f]);
                            saida.push(' ');
                            saida.push_str(OCULTO);
                            i = h;
                            continue;
                        }
                    }
                    let parece_token = chars[k..f].iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | '.' | '_' | '-' | '~'));
                    if f > k && (!esquema || (f - k >= 8 && parece_token)) {
                        saida.extend(&chars[j..k]);
                        saida.push_str(OCULTO);
                        i = f;
                        continue;
                    }
                }
            }
            i = j;
            continue;
        }
        saida.push(chars[i]);
        i += 1;
    }
    saida
}

// Tokens com prefixo conhecido, de 12+ caracteres
fn tokens_conhecidos(t: &str) -> String {
    let mut saida = String::new();
    let mut atual = String::new();
    let fechar = |atual: &mut String, saida: &mut String| {
        if atual.chars().count() >= 12 && PREFIXOS.iter().any(|p| atual.starts_with(p)) {
            saida.push_str(OCULTO);
        } else {
            saida.push_str(atual);
        }
        atual.clear();
    };
    for c in t.chars() {
        if c.is_alphanumeric() || matches!(c, '_' | '-' | '.') {
            atual.push(c);
        } else {
            fechar(&mut atual, &mut saida);
            saida.push(c);
        }
    }
    fechar(&mut atual, &mut saida);
    saida
}

// A chave (header, query, campo) tem nome de segredo? Então o valor nunca sai
pub fn chave_secreta(chave: &str) -> bool {
    let k = sem_percent(&sem_controles(chave)).trim().to_string();
    // camelCase também: privateKey → private_key
    let mut separado = String::new();
    for (i, c) in chave.trim().chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            separado.push('_');
        }
        separado.push(c);
    }
    rotulo_secreto(&k) || rotulo_secreto(&crate::compartilhado::confusos::dobrar(&separado))
}

// Cartão (13–19 dígitos que passam no Luhn) e CPF formatado: viram [oculto]
fn numeros_sensiveis(t: &str) -> String {
    let chars: Vec<char> = t.chars().collect();
    let mut saida = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() && (i == 0 || !chars[i - 1].is_ascii_alphanumeric()) {
            // Os grupos de dígitos seguidos, separados por um espaço, hífen ou ponto
            let mut grupos: Vec<(usize, usize)> = Vec::new();
            let mut j = i;
            loop {
                let ini = j;
                while j < chars.len() && chars[j].is_ascii_digit() {
                    j += 1;
                }
                grupos.push((ini, j));
                if j + 1 < chars.len() && matches!(chars[j], ' ' | '-' | '.') && chars[j + 1].is_ascii_digit() {
                    j += 1;
                } else {
                    break;
                }
            }
            // Da janela mais longa para a mais curta, a partir do primeiro grupo
            let mut achou = None;
            for fim in (0..grupos.len()).rev() {
                let (a, _) = grupos[0];
                let (_, b) = grupos[fim];
                let bruto: String = chars[a..b].iter().collect();
                let digitos: String = bruto.chars().filter(char::is_ascii_digit).collect();
                let cpf = digitos.len() == 11 && bruto.len() == 14 && bruto.chars().nth(3) == Some('.') && bruto.chars().nth(11) == Some('-') && cpf_valido(&digitos);
                if cpf || ((13..=19).contains(&digitos.len()) && luhn(&digitos)) {
                    achou = Some(b);
                    break;
                }
            }
            match achou {
                Some(b) => {
                    saida.push_str(OCULTO);
                    i = b;
                }
                None => {
                    let (a, b) = grupos[0];
                    saida.extend(&chars[a..b]);
                    i = b;
                }
            }
            continue;
        }
        saida.push(chars[i]);
        i += 1;
    }
    saida
}

// Confere os dois dígitos do CPF
fn cpf_valido(d: &str) -> bool {
    let n: Vec<u32> = d.chars().filter_map(|c| c.to_digit(10)).collect();
    let dv = |k: usize| {
        let soma: u32 = (0..k).map(|i| n[i] * (k as u32 + 1 - i as u32)).sum();
        let r = (soma * 10) % 11;
        if r == 10 { 0 } else { r }
    };
    n.len() == 11 && n.iter().any(|x| *x != n[0]) && dv(9) == n[9] && dv(10) == n[10]
}

// Confere o dígito do Luhn
fn luhn(d: &str) -> bool {
    let soma: u32 = d
        .chars()
        .rev()
        .filter_map(|c| c.to_digit(10))
        .enumerate()
        .map(|(i, n)| if i % 2 == 1 { if n * 2 > 9 { n * 2 - 9 } else { n * 2 } } else { n })
        .sum();
    soma % 10 == 0
}

// Oculta cada texto de um JSON (as chaves com nome de segredo perdem o valor); continua JSON
pub fn ocultar_json(v: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::String(s) => Value::String(ocultar(s)),
        Value::Array(a) => Value::Array(a.iter().map(ocultar_json).collect()),
        Value::Object(m) => Value::Object(
            m.iter()
                .map(|(k, x)| {
                    let valor = if chave_secreta(k) && !x.is_null() && x.as_str() != Some("") { Value::String(OCULTO.into()) } else { ocultar_json(x) };
                    (ocultar(k), valor)
                })
                .collect(),
        ),
        outro => outro.clone(),
    }
}

// Os segredos conhecidos (valores das variáveis secretas): somem do texto
pub fn ocultar_valores(texto: &str, segredos: &[String]) -> String {
    let mut t = texto.to_string();
    let mut lista: Vec<&String> = segredos.iter().filter(|s| s.chars().count() >= 4).collect();
    lista.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for s in lista {
        t = t.replace(s.as_str(), OCULTO);
    }
    t
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn oculta_os_segredos() {
        assert_eq!(ocultar("Authorization: Bearer abc.def"), "Authorization: Bearer [oculto]");
        assert_eq!(ocultar("token = X1 e nada"), "token = [oculto] e nada");
        assert_eq!(ocultar("http://h/x?api_key=AAA&b=2"), "http://h/x?api_key=[oculto]&b=2");
        assert_eq!(ocultar("https://ana:segredo@h/x"), "https://ana:[oculto]@h/x");
        assert_eq!(ocultar("leve ghp_abcdefghijklmnop123"), "leve [oculto]");
        assert_eq!(ocultar("{\"senha\": \"x9\"}"), "{\"senha\":\"[oculto]\"}");
        assert_eq!(ocultar("monkey: 1"), "monkey: 1");
        assert_eq!(ocultar_valores("a s3cr3t b", &["s3cr3t".into()]), "a [oculto] b");
        assert_eq!(sem_controles("a\u{202E}b\nc"), "ab\nc");
        assert!(chave_secreta("X-Api-Key") && chave_secreta("x-auth-token") && chave_secreta("Cookie"));
        assert!(!chave_secreta("Content-Type") && !chave_secreta("monkey"));
        assert_eq!(ocultar("x Bearer abcdef123456 y"), "x Bearer [oculto] y");
        assert_eq!(ocultar("<password>p4ss</password>"), "<password>[oculto]</password>");
        assert_eq!(ocultar("a senha é segredo1"), "a senha é [oculto]");
        assert_eq!(ocultar("?t%6Fken=abc&b=1"), "?t%6Fken=[oculto]&b=1");
        assert_eq!(ocultar("sk_live_abcdefghij12"), "[oculto]");
        assert!(!ocultar(r#"{\"password\":\"x9y8\"}"#).contains("x9y8"));
        assert!(chave_secreta("X-Session-Id") && chave_secreta("t%6Fken") && chave_secreta("cvv"));
        let longo = format!("{} token=SEGREDOLONGO", "a".repeat(4090));
        assert!(!cortar(&ocultar(&longo), 4096).contains("SEGR"));
        assert_eq!(ocultar("prd\u{200B}x"), "prdx");
        assert!(!ocultar(r#"{"password":"P1","cookie":"C1","a":"Bearer abcdefgh12"}"#).contains("P1"));
        assert!(!ocultar("motivo Cookie: abc e token=xyz123").contains("xyz123"));
        assert!(ocultar("zip_code=01234 country_code=BR").contains("01234"));
        assert_eq!(ocultar("Basic usage: rode"), "Basic usage: rode");
        assert!(!ocultar("-----BEGIN PRIVATE KEY-----\nMIIabc\n-----END PRIVATE KEY-----").contains("MIIabc"));
        assert!(!ocultar("cartão 4111 1111 1111 1111 cpf 123.456.789-09").contains("4111"));
        assert!(!ocultar("cpf 123.456.789-09").contains("789"));
        assert!(chave_secreta("privateKey") && chave_secreta("X-Csrf-Token") && chave_secreta("Аuthorization") && !chave_secreta("code_path"));
        assert!(!ocultar(r#"{"tok\u0065n":"v1v1v1"}"#).contains("v1v1v1"));
        assert!(!ocultar(r#"{"secret":["a1a1a1"]}"#).contains("a1a1a1"));
        assert!(!ocultar("{\"a\":\"x\"} Authorization: Basic dXNlcjpzZW5oYQ==").contains("dXNl"));
        assert!(!ocultar("Аuthorization: Bearer abcdefgh123").contains("abcdefgh"));
        let c = ocultar("4111111111111111 123.456.789-09");
        assert!(!c.contains("4111") && !c.contains("789"), "{c}");
        assert!(!ocultar("Bearer\u{a0}abcdefgh12345").contains("abcdefgh"));
        assert!(!ocultar("x Authorization: Custom ABC123 SEG2").contains("SEG2"));
        assert!(!ocultar("x Cookie: sid=a1; y=SEG3").contains("SEG3"));
        assert!(!ocultar("Bearer\nTOKENTOKEN99").contains("TOKENTOKEN99"));
        assert!(!ocultar("senha:\nX9X9").contains("X9X9"));
        assert!(chave_secreta("pass\u{E0020}word") && chave_secreta("to\u{3164}ken"));
        assert!(!chave_secreta("secretaria") && !chave_secreta("tokenizer") && chave_secreta("accessToken"));
        assert!(ocultar("cpf 111.222.333-00").contains("333"));
        for t in ["Authorization: Bearer\nTOK3NTOK3N", "Authorization:\nCustom TOK3NTOK3N", "a senha é\nTOK3NTOK3N", "x-Authorization: a TOK3NTOK3N", "xAuthorization: a TOK3NTOK3N"] {
            assert!(!ocultar(t).contains("TOK3N"), "{t}: {}", ocultar(t));
        }
        for k in ["secrets", "tokens", "refresh_tokens", "auth_tokens", "senhas", "passphrase", "PHPSESSID", "access_key", "segredo", "mfa_code"] {
            assert!(chave_secreta(k), "{k}");
        }
        assert_eq!(cortar("a\nb", 10), "a\nb");
        assert_eq!(valor_estruturado("Content-Type", "application/json", 100), "application/json");
        assert_eq!(valor_estruturado("X-Qualquer", "abc", 100), OCULTO);
        assert_eq!(valor_estruturado("Cоntent-Type", "x", 100), OCULTO);
        assert_eq!(url_segura("http://a:b@h/x?page=2&q=segredo#frag", 200), "http://h/x?page=2&q=[oculto]");
        assert_eq!(url_segura("{{base}}/itens?api_key=AAA&limit=5", 200), "{{base}}/itens?api_key=[oculto]&limit=5");
        assert_eq!(url_segura("https://h:8443/v1/u/abcdefghijklmnopqrstuvwxyz0123/x", 200), "https://h:8443/v1/u/[oculto]/x");
        assert_eq!(url_segura("http://127.0.0.1:9/", 200), "http://127.0.0.1:9/");
        for u in ["http://h/?format=ghp_abcdefghijklmnopQQ9Q", "http://h/?lang=eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.QQ9Qabc", "http://127.0.0.1/a;jsessionid=QQ9Q",
                  "{{base}}/a;token=QQ9Q", "{{base}}/{{ghp_abcdefghijklmnopQQ9Q}}", "{{QQ9QaGVsbG8gd29ybGQgdGhpcyBpcyBsb25n}}/x", "http://h/sk_live_QQ9Qab"] {
            let r = url_segura(u, 200);
            assert!(!r.contains("QQ9Q"), "{u} -> {r}");
        }
        assert_eq!(url_segura("http://h/a;x=1/b?format=json", 200), "http://h/a;[oculto]/b?format=json");
        for u in ["http://h/?page=sk%5Flive%5FQQ8Qabcdef", "http://h/?page=Bearer%20QQ8Q", "http://h/?page=token%3DQQ8Q", "http://h/?page=QQ8Q%00",
                  "http://h/a%3bsid=QQ8Q", "http://h/a/sid%3DQQ8Q", "http://h/a/token%3aQQ8Q", "http://h/?page=1&page=QQ8Q", "http://h/a%E2%80%AEQQ8Q"] {
            let r = url_segura(u, 200);
            assert!(!r.contains("QQ8Q"), "{u} -> {r}");
        }
        assert_eq!(url_segura("{{base}}", 200), "{{base}}");
        assert_eq!(url_segura("http://h/meu%20arquivo", 200), "http://h/meu%20arquivo");
        // Regra positiva por nome
        assert_eq!(valor_estruturado("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36", 200), "Mozilla/5.0");
        assert_eq!(valor_estruturado("User-Agent", "curl/8.5.0", 200), "curl/8.5.0");
        assert_eq!(valor_estruturado("User-Agent", "aGVsbG8gd29ybGQgdGhpcyBpcyBsb25nX3h4", 200), OCULTO);
        assert_eq!(valor_estruturado("Accept-Encoding", "gzip, deflate, br", 200), "gzip");
        assert_eq!(valor_estruturado("Content-Type", "application/json; charset=utf-8", 200), "application/json; charset=utf-8");
        assert_eq!(valor_estruturado("Content-Type", "multipart/form-data; boundary=----x123", 200), "multipart/form-data; boundary=[oculto]");
        assert_eq!(valor_estruturado("Accept", "text/html, application/json;q=0.9, */*;q=0.8", 200), "text/html, application/json; q=0.9, */*; q=0.8");
        for (k, v) in [("sort", "5e1f8400-e29b-41d4-a716-SEK655440000"), ("sort", "ghp_SEK1234"), ("order", "xoxb-SEK-1"), ("format", "SEK655440000"),
                       ("Content-Type", "application/5e1f8400-e29b-41d4"), ("Content-Type", "SEK103/x"), ("Content-Type", "text/plain; charset=SEK123"),
                       ("Content-Type", "text/plain; charset=utf-8; charset=utf-8"), ("User-Agent", "ghp_SEK1234"), ("User-Agent", "sk_live_SEK/1"),
                       ("User-Agent", "5e1f8400-e29b"), ("Accept-Encoding", "SEK1234")] {
            assert_eq!(valor_estruturado(k, v, 200), OCULTO, "{k}={v}");
        }
        assert_eq!(valor_estruturado("sort", "-created_at,nome:desc", 200), "-created_at,nome:desc");
        assert_eq!(valor_estruturado("lang", "pt-BR", 200), "pt-BR");
        for v in ["sk_live_SEK", "gho_SEK", "ghp_SEK", "npm_SEK", "hf_SEK", "sk-proj-SEK"] {
            assert_eq!(valor_estruturado("sort", v, 99), OCULTO, "{v}");
            assert!(!url_segura(&format!("http://h/{v}"), 99).contains("SEK"), "{v}");
        }
        assert!(!url_segura("http://h/a/senha%20SEKx", 99).contains("SEK"));
        assert!(url_segura("http://h/?page=SEKX&page=2", 200).ends_with("page=[oculto]&page=[oculto]"));
        for (k, v) in [("Content-Type", "application/json; token=abc"), ("Accept", "Bearer abc"), ("page", "1234567"), ("page", "1a"), ("limit", "%31"),
                       ("sort", "nome desc"), ("User-Agent", "Bearer abc"), ("format", "ghp_abcdefghijklmnopQQ9Q"), ("lang", "aGVsbG8gd29ybGQgdGhpcyBpcyBsb25n"), ("Cache-Control", "no-cache")] {
            assert_eq!(valor_estruturado(k, v, 200), OCULTO, "{k}={v}");
        }
        assert_eq!(valor_estruturado("sort", "nome,-data", 200), "nome,-data");
        assert_eq!(valor_estruturado("page", "12", 200), "12");
        for u in ["http://ghp_abcdefghijklmnop@127.0.0.1/", "//u:S3NH4@host", "u:S3NH4@host/a", "http:\\\\u:S3NH4@h", "http://h/?U13semvalor",
                  "http://h/?token%3DU13semvalor", "https:/U9U9:pw@127.0.0.1/", "http:/U9U9@host", "http:///U9U9@host/x", "http://h/?page\u{200b}=U9U9",
                  "http://h/?page\u{0}=U9U9", "javascript:alert(U9U9)", "http://h\u{FF20}U9U9/", "ftp://U9U9:x@h/"] {
            let r = url_segura(u, 200);
            assert!(!r.contains("U9U9") && !r.contains("S3NH4") && !r.contains("ghp_") && !r.contains("U13"), "{u} -> {r}");
        }
        assert!(!ocultar("senha é — K8K8").contains("K8K8") && !ocultar("senha é – K2K9").contains("K2K9"));
        assert!(!nome_permitido("Ассept") && !nome_permitido("Ａccept") && !nome_permitido("page%00") && nome_permitido("Accept"));
        assert!(!ocultar("senha é: K1K1").contains("K1K1") && !ocultar("senha é - K2K2").contains("K2K2"));
        let t = ocultar("a senha é\nJ34J\nAuthorization:\nCustom J35J");
        assert!(!t.contains("J34J") && !t.contains("J35J"), "{t}");
        assert_eq!(json_so_forma(&serde_json::json!({"a": "x", "n": 1, "l": [true], "format": "json"})).to_string(), r#"{"a":"[oculto]","n":"[oculto]","l":[true],"format":"json"}"#);
    }
}
