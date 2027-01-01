//! Os pares chave/valor editados como texto (o "bulk edit" do Postman): uma linha por par,
//! `#` ou `//` no começo desliga a linha. Query: `chave = valor`; path param: `:id = 7`;
//! headers: `Chave: valor`; form-data com arquivo: `campo = @/caminho/arquivo`.

use super::modelo::{ArquivoEscolhido, CampoForm, Par, Variavel, novo_id};

// #region Texto → pares
// Lê as linhas no separador dado (= ou :), reaproveitando os ids pela ordem
pub fn ler(texto: &str, separador: char, antigos: &[Par]) -> Vec<Par> {
    linhas(texto, separador)
        .into_iter()
        .enumerate()
        .map(|(i, (chave, valor, ligado))| Par {
            id: antigos.get(i).map_or_else(novo_id, |p| p.id.clone()),
            key: chave,
            value: valor,
            enabled: ligado,
        })
        .collect()
}

// Separa os params: linhas com ":" no começo são de caminho, as outras de query
pub fn ler_params(texto: &str, query: &[Par], caminho: &[Par]) -> (Vec<Par>, Vec<Par>) {
    let (mut q, mut c): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for linha in texto.lines() {
        let sem = desligada(linha).map_or(linha.trim(), |l| l.trim());
        if sem.starts_with(':') {
            c.push(linha.replacen(':', "", 1));
        } else {
            q.push(linha.to_string());
        }
    }
    (
        ler(&q.join("\n"), '=', query),
        ler(&c.join("\n"), '=', caminho),
    )
}

// Campos de formulário: "@" no começo do valor é um arquivo ("\@" é o texto com @)
pub fn ler_form(texto: &str, antigos: &[CampoForm]) -> Vec<CampoForm> {
    linhas(texto, '=')
        .into_iter()
        .enumerate()
        .map(|(i, (chave, valor, ligado))| {
            let id = antigos.get(i).map_or_else(novo_id, |c| c.id.clone());
            // "\@texto": um texto que começa com @ (não é arquivo)
            if let Some(texto) = valor.strip_prefix('\\').filter(|t| t.starts_with('@')) {
                return CampoForm { id, key: chave, value: texto.to_string(), tipo: "text".into(), enabled: ligado, file_info: None };
            }
            match valor.strip_prefix('@') {
                Some(caminho) if !caminho.trim().is_empty() => {
                    let caminho = caminho.trim().to_string();
                    let nome = crate::compartilhado::arquivo::nome_do_arquivo(&caminho).to_string();
                    CampoForm {
                        id,
                        key: chave,
                        value: String::new(),
                        tipo: "file".into(),
                        enabled: ligado,
                        file_info: Some(ArquivoEscolhido {
                            name: nome,
                            path: caminho,
                        }),
                    }
                }
                // "@" sozinho: arquivo ainda não escolhido (o envio pede para escolher)
                Some(_) => CampoForm {
                    id,
                    key: chave,
                    value: String::new(),
                    tipo: "file".into(),
                    enabled: ligado,
                    file_info: Some(ArquivoEscolhido {
                        name: antigos.get(i).and_then(|c| c.file_info.as_ref()).map(|a| a.name.clone()).unwrap_or_default(),
                        path: String::new(),
                    }),
                },
                None => CampoForm {
                    id,
                    key: chave,
                    value: valor,
                    tipo: "text".into(),
                    enabled: ligado,
                    file_info: None,
                },
            }
        })
        .collect()
}
// #endregion

// #region Pares → texto
// Escreve os pares, um por linha
pub fn escrever(pares: &[Par], separador: &str) -> String {
    pares
        .iter()
        .map(|p| linha(&p.key, &p.value, separador, p.enabled, ""))
        .collect::<Vec<_>>()
        .join("\n")
}

// Escreve query e path params juntos (os de caminho com ":")
pub fn escrever_params(query: &[Par], caminho: &[Par]) -> String {
    let mut saida: Vec<String> = query
        .iter()
        .map(|p| linha(&p.key, &p.value, " = ", p.enabled, ""))
        .collect();
    saida.extend(
        caminho
            .iter()
            .map(|p| linha(&p.key, &p.value, " = ", p.enabled, ":")),
    );
    saida.join("\n")
}

// Escreve os campos de formulário (arquivo como @caminho)
pub fn escrever_form(campos: &[CampoForm]) -> String {
    campos
        .iter()
        .map(|c| {
            let valor = match (&c.tipo[..], &c.file_info) {
                ("file", Some(a)) => format!("@{}", a.path),
                // Texto que começa com @ vai escapado, para não virar arquivo ao reler
                _ if c.value.trim_start().starts_with('@') => format!("\\{}", c.value.trim_start()),
                _ => c.value.clone(),
            };
            linha(&c.key, &valor, " = ", c.enabled, "")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Variáveis
// Lê variáveis "chave = valor" (linhas com # ficam de fora; "!chave" é secreta),
// reaproveitando os ids pela chave
pub fn ler_variaveis(texto: &str, antigas: &[Variavel]) -> Vec<Variavel> {
    linhas(texto, '=')
        .into_iter()
        .filter(|(chave, _, ligada)| *ligada && !chave.trim_start_matches('!').is_empty())
        .map(|(chave, valor, _)| {
            // "valor  # comentário": o comentário (com espaço antes) não entra no valor
            let valor = match valor.find(" #") {
                Some(i) => valor[..i].trim_end().to_string(),
                None => valor,
            };
            let (chave, secret) = match chave.strip_prefix('!') {
                Some(c) => (c.trim().to_string(), true),
                None => (chave, false),
            };
            // A descrição (do formulário) fica com a chave
            let antiga = antigas.iter().find(|v| v.key == chave);
            Variavel {
                description: antiga.and_then(|v| v.description.clone()),
                id: antiga.map_or_else(novo_id, |v| v.id.clone()),
                key: chave,
                value: valor,
                secret,
            }
        })
        .collect()
}

// Escreve as variáveis, uma por linha
pub fn escrever_variaveis(variaveis: &[Variavel]) -> String {
    variaveis
        .iter()
        .map(|v| {
            let chave = if v.secret {
                format!("!{}", v.key)
            } else {
                v.key.clone()
            };
            linha(&chave, &v.value, " = ", true, "")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Auxiliares
// As linhas não vazias como (chave, valor, ligada)
fn linhas(texto: &str, separador: char) -> Vec<(String, String, bool)> {
    texto
        .lines()
        .filter_map(|bruta| {
            let (resto, ligada) = match desligada(bruta) {
                Some(r) => (r, false),
                None => (bruta, true),
            };
            let resto = resto.trim();
            if resto.is_empty() {
                return None;
            }
            let (chave, valor) = resto.split_once(separador).unwrap_or((resto, ""));
            Some((chave.trim().to_string(), valor.trim().to_string(), ligada))
        })
        .collect()
}

// O resto da linha quando ela começa com # ou //
fn desligada(linha: &str) -> Option<&str> {
    let t = linha.trim_start();
    t.strip_prefix("//").or_else(|| t.strip_prefix('#'))
}

// Uma linha "chave sep valor", com # quando desligada
fn linha(chave: &str, valor: &str, separador: &str, ligada: bool, prefixo: &str) -> String {
    let marca = if ligada { "" } else { "# " };
    if valor.is_empty() {
        format!("{marca}{prefixo}{chave}")
    } else {
        format!("{marca}{prefixo}{chave}{separador}{valor}")
    }
}
// #endregion

// #region Testes
// #region Sugestões de header
/// Os nomes de header mais usados (como o datalist da versão anterior, e mais alguns).
pub const NOMES_HEADER: &[&str] = &[
    "Accept", "Accept-Encoding", "Accept-Language", "Authorization", "Cache-Control",
    "Content-Type", "Cookie", "If-None-Match", "Origin", "Referer", "User-Agent",
    "X-Api-Key", "X-Requested-With", "X-Request-Id",
];

/// Valores comuns de Content-Type e Accept.
pub const TIPOS_CONTEUDO: &[&str] = &[
    "application/json", "application/x-www-form-urlencoded", "multipart/form-data",
    "text/plain", "text/html", "application/xml", "application/octet-stream",
    "application/graphql", "*/*",
];

// Dentro de "{{…" antes do cursor (em caracteres): o digitado e onde ele começa
pub fn chave_em_digitacao(texto: &str, cursor: usize) -> Option<(String, usize)> {
    let chars: Vec<char> = texto.chars().collect();
    let cursor = cursor.min(chars.len());
    let mut i = cursor;
    while i > 0 && (chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '_' | '-' | '.' | '$')) {
        i -= 1;
    }
    (i >= 2 && chars[i - 1] == '{' && chars[i - 2] == '{')
        .then(|| (chars[i..cursor].iter().collect(), i))
}

// O que sugerir no cursor (índice em caracteres): (sugestões, início do trecho a trocar)
pub fn sugestoes_header(texto: &str, cursor: usize) -> Option<(Vec<String>, usize)> {
    let chars: Vec<char> = texto.chars().collect();
    let cursor = cursor.min(chars.len());
    let inicio_linha = chars[..cursor].iter().rposition(|c| *c == '\n').map_or(0, |i| i + 1);
    let linha: String = chars[inicio_linha..cursor].iter().collect();
    let sem_hash = linha.trim_start_matches('#');
    let deslocado = inicio_linha + (linha.chars().count() - sem_hash.chars().count());
    match sem_hash.split_once(':') {
        // No nome: os nomes que começam com o digitado
        None => {
            let digitado = sem_hash.trim_start().to_lowercase();
            let lista: Vec<String> = NOMES_HEADER
                .iter()
                .filter(|n| n.to_lowercase().starts_with(&digitado) && n.to_lowercase() != digitado)
                .map(|n| format!("{n}: "))
                .collect();
            let brancos = sem_hash.chars().count() - sem_hash.trim_start().chars().count();
            (!lista.is_empty()).then_some((lista, deslocado + brancos))
        }
        // No valor de Content-Type/Accept: os tipos
        Some((nome, valor)) => {
            let nome = nome.trim().to_lowercase();
            if nome != "content-type" && nome != "accept" {
                return None;
            }
            let digitado = valor.trim_start();
            let lista: Vec<String> = TIPOS_CONTEUDO
                .iter()
                .filter(|t| t.starts_with(digitado) && **t != digitado)
                .map(|t| t.to_string())
                .collect();
            let antes = sem_hash.chars().count() - digitado.chars().count();
            (!lista.is_empty()).then_some((lista, deslocado + antes))
        }
    }
}
// #endregion

// #region URL e query espelhadas
// Decodifica %XX e + (como o navegador lê a query); inválido fica como está
pub fn decodificar(texto: &str) -> String {
    let b = texto.as_bytes();
    let mut saida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => saida.push(b' '),
            b'%' if i + 2 < b.len() && texto.is_char_boundary(i + 3) => {
                match u8::from_str_radix(&texto[i + 1..i + 3], 16) {
                    Ok(v) => {
                        saida.push(v);
                        i += 2;
                    }
                    Err(_) => saida.push(b'%'),
                }
            }
            c => saida.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}

// Separa a URL em base, query crua (sem o ?) e fragmento (com o #)
fn partes_da_url(url: &str) -> (&str, Option<&str>, &str) {
    let (antes, fragmento) = match url.find('#') {
        Some(i) => (&url[..i], &url[i..]),
        None => (url, ""),
    };
    match antes.find('?') {
        Some(i) => (&antes[..i], Some(&antes[i + 1..]), fragmento),
        None => (antes, None, fragmento),
    }
}

// Os pares da query da URL: (texto cru, chave lida, valor lido), na ordem
pub fn query_da_url(url: &str) -> Vec<(String, String, String)> {
    let (_, query, _) = partes_da_url(url);
    query
        .unwrap_or("")
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (p.to_string(), decodificar(k), decodificar(v))
        })
        .collect()
}

// A URL mudou: as linhas ativas da query passam a ser as da URL (as desligadas ficam)
pub fn query_pela_url(url: &str, antigas: &[Par]) -> Vec<Par> {
    let mut usadas = vec![false; antigas.len()];
    let mut novas: Vec<Par> = query_da_url(url)
        .into_iter()
        .map(|(_, k, v)| {
            let achada = antigas
                .iter()
                .enumerate()
                .find(|(i, p)| !usadas[*i] && p.enabled && p.key == k);
            let id = match achada {
                Some((i, p)) => {
                    usadas[i] = true;
                    p.id.clone()
                }
                None => super::modelo::novo_id(),
            };
            Par { id, key: k, value: v, enabled: true }
        })
        .collect();
    novas.extend(antigas.iter().filter(|p| !p.enabled).cloned());
    novas
}

// Codifica para a query, deixando {{variável}} como está
fn codificar_com_variaveis(texto: &str) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(i) = resto.find("{{") {
        let Some(f) = resto[i..].find("}}") else { break };
        saida.push_str(&super::montagem::codificar(&resto[..i]));
        saida.push_str(&resto[i..i + f + 2]);
        resto = &resto[i + f + 2..];
    }
    saida.push_str(&super::montagem::codificar(resto));
    saida
}

// A query mudou: reescreve a query da URL na ordem das linhas ativas; o par que não mudou
// guarda o texto que estava (o encoding de quem digitou)
pub fn url_pela_query(url: &str, query: &[Par]) -> String {
    let (base, _, fragmento) = partes_da_url(url);
    let mut cruas = query_da_url(url);
    let partes: Vec<String> = query
        .iter()
        .filter(|p| p.enabled && !p.key.trim().is_empty())
        .map(|p| {
            match cruas.iter().position(|(_, k, v)| *k == p.key && *v == p.value) {
                Some(i) => cruas.remove(i).0,
                None if p.value.is_empty() => codificar_com_variaveis(&p.key),
                None => format!("{}={}", codificar_com_variaveis(&p.key), codificar_com_variaveis(&p.value)),
            }
        })
        .collect();
    if partes.is_empty() {
        format!("{base}{fragmento}")
    } else {
        format!("{base}?{}{fragmento}", partes.join("&"))
    }
}
// #endregion

// #region Path params da URL
// Os nomes de path param na URL (:id ou {id}, não {{var}}), só no caminho (a porta não conta)
pub fn path_params_da_url(url: &str) -> Vec<String> {
    let depois_do_host = match url.find("://") {
        Some(i) => url[i + 3..].find('/').map_or("", |j| &url[i + 3 + j..]),
        None => url,
    };
    let caminho = depois_do_host.split(['?', '#']).next().unwrap_or("");
    let mut nomes: Vec<String> = Vec::new();
    for trecho in caminho.split('/') {
        let nome = if let Some(n) = trecho.strip_prefix(':') {
            n
        } else if trecho.starts_with('{') && !trecho.starts_with("{{") && trecho.ends_with('}') {
            &trecho[1..trecho.len() - 1]
        } else {
            continue;
        };
        let valido = nome.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')
            && nome.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
        if valido && !nomes.iter().any(|n| n == nome) {
            nomes.push(nome.to_string());
        }
    }
    nomes
}

// Acrescenta os path params novos da URL (vazios), sem mexer nos que já existem; diz se mudou
pub fn incluir_path_params(url: &str, params: &mut Vec<Par>) -> bool {
    let mut mudou = false;
    for nome in path_params_da_url(url) {
        if !params.iter().any(|p| p.key == nome) {
            params.push(Par {
                id: super::modelo::novo_id(),
                key: nome,
                value: String::new(),
                enabled: true,
            });
            mudou = true;
        }
    }
    mudou
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn chave_digitada_depois_de_chaves() {
        assert_eq!(chave_em_digitacao("Bearer {{to", 11), Some(("to".into(), 9)));
        assert_eq!(chave_em_digitacao("{{", 2), Some((String::new(), 2)));
        assert_eq!(chave_em_digitacao("café {{ab", 9), Some(("ab".into(), 7)));
        assert_eq!(chave_em_digitacao("{x", 2), None);
        assert_eq!(chave_em_digitacao("{{a}} b", 7), None);
    }

    #[test]
    fn ida_e_volta() {
        let texto = "Accept: application/json\n# X-Off: 1\nAuthorization: Bearer a:b";
        let pares = ler(texto, ':', &[]);
        assert_eq!(pares.len(), 3);
        assert!(!pares[1].enabled);
        assert_eq!(pares[2].value, "Bearer a:b");
        assert_eq!(escrever(&pares, ": "), texto);
        let ids: Vec<String> = pares.iter().map(|p| p.id.clone()).collect();
        let de_novo = ler("Accept: x", ':', &pares);
        assert_eq!(de_novo[0].id, ids[0]);
    }

    #[test]
    fn params_e_form() {
        let (q, c) = ler_params("q = a b\n:id = 7\n// :off = 1", &[], &[]);
        assert_eq!((q.len(), c.len()), (1, 2));
        assert_eq!((c[0].key.as_str(), c[0].value.as_str()), ("id", "7"));
        assert!(!c[1].enabled);
        assert_eq!(escrever_params(&q, &c), "q = a b\n:id = 7\n# :off = 1");
        let f = ler_form("nome = Eder\nfoto = @/tmp/a b.png", &[]);
        assert_eq!(f[1].tipo, "file");
        assert_eq!(f[1].file_info.as_ref().unwrap().name, "a b.png");
        assert_eq!(escrever_form(&f), "nome = Eder\nfoto = @/tmp/a b.png");
        let v = ler_variaveis("base_url = http://x\n# fora = 1\ntoken = a=b", &[]);
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].value, "a=b");
        assert_eq!(escrever_variaveis(&v), "base_url = http://x\ntoken = a=b");
    }

    // "!chave = valor" é secreta, e escrever devolve o "!"
    #[test]
    fn variavel_secreta_no_editor() {
        let v = ler_variaveis("base = http://h\n!token = abc\n! = x", &[]);
        assert_eq!(v.len(), 2);
        assert!(!v[0].secret && v[1].secret);
        assert_eq!((v[1].key.as_str(), v[1].value.as_str()), ("token", "abc"));
        assert_eq!(escrever_variaveis(&v), "base = http://h\n!token = abc");
    }
}
// #endregion

#[cfg(test)]
mod testes_path {
    use super::*;

    // :id e {id} no caminho viram params; porta, {{var}} e query não
    #[test]
    fn path_params_detectados() {
        assert_eq!(
            path_params_da_url("http://h:8080/users/:id/posts/{post_id}?x=:nao#:nem"),
            ["id", "post_id"]
        );
        assert!(path_params_da_url("{{base_url}}/a/{{x}}").is_empty());
        let mut p = vec![];
        assert!(incluir_path_params("{{base}}/u/:id", &mut p));
        p[0].value = "7".into();
        assert!(!incluir_path_params("{{base}}/u/:id", &mut p));
        assert_eq!(p[0].value, "7");
    }
}

#[cfg(test)]
mod testes_espelho {
    use super::*;

    fn par(k: &str, v: &str, ligado: bool) -> Par {
        Par { id: k.into(), key: k.into(), value: v.into(), enabled: ligado }
    }

    // URL -> query e query -> URL, com ordem, encoding, fragmento e linha desligada
    #[test]
    fn url_e_query_espelhadas() {
        let antigas = vec![par("off", "1", false), par("b", "x", true)];
        let q = query_pela_url("http://h/p?b=2&a=caf%C3%A9+x&b=3#frag", &antigas);
        let chaves: Vec<_> = q.iter().map(|p| (p.key.as_str(), p.value.as_str(), p.enabled)).collect();
        assert_eq!(chaves, [("b", "2", true), ("a", "café x", true), ("b", "3", true), ("off", "1", false)]);
        assert_eq!(q[0].id, "b");
        // Sem mudança: a URL volta igual, com o + e o %C3%A9 de quem digitou
        assert_eq!(url_pela_query("http://h/p?b=2&a=caf%C3%A9+x&b=3#frag", &q), "http://h/p?b=2&a=caf%C3%A9+x&b=3#frag");
        // Uma linha nova e uma alterada; variável fica sem codificar
        let mut q2 = q.clone();
        q2[2].value = "a b&c".into();
        q2.push(par("t", "{{token}}", true));
        assert_eq!(
            url_pela_query("http://h/p?b=2&a=caf%C3%A9+x&b=3#frag", &q2),
            "http://h/p?b=2&a=caf%C3%A9+x&b=a%20b%26c&t={{token}}#frag"
        );
        // Desligar todas tira a query
        let nenhuma: Vec<Par> = q.iter().map(|p| Par { enabled: false, ..p.clone() }).collect();
        assert_eq!(url_pela_query("http://h/p?b=2#f", &nenhuma), "http://h/p#f");
        assert_eq!(decodificar("100%"), "100%");
    }
}

#[cfg(test)]
mod testes_sugestoes {
    use super::*;

    // Nome no começo da linha, valor do Content-Type e nada num header qualquer
    #[test]
    fn sugere_nome_e_tipo() {
        let (l, ini) = sugestoes_header("Accept: */*\ncont", 16).unwrap();
        assert_eq!((l, ini), (vec!["Content-Type: ".to_string()], 12));
        let (l, ini) = sugestoes_header("Content-Type: application/j", 27).unwrap();
        assert_eq!((l, ini), (vec!["application/json".to_string()], 14));
        assert!(sugestoes_header("X-A: b", 6).is_none());
        let (_, ini) = sugestoes_header("#au", 3).unwrap();
        assert_eq!(ini, 1);
    }
}


#[cfg(test)]
mod testes_arroba {
    use super::*;

    #[test]
    fn texto_com_arroba_nao_vira_arquivo() {
        let campos = vec![CampoForm { id: "1".into(), key: "a".into(), value: "@/etc/hosts".into(), tipo: "text".into(), enabled: true, file_info: None }];
        let texto = escrever_form(&campos);
        assert_eq!(texto, "a = \\@/etc/hosts");
        let lidos = ler_form(&texto, &campos);
        assert_eq!(lidos[0].tipo, "text");
        assert_eq!(lidos[0].value, "@/etc/hosts");
        assert!(lidos[0].file_info.is_none());
    }
}
