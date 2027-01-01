#[allow(unused_imports)]
use super::*;

// #region cURL → requisição
// Lê um comando curl (como o "Copy as cURL" do navegador) e monta a requisição
pub fn de_curl(texto: &str) -> Result<Requisicao, String> {
    let partes = palavras(texto)?;
    let mut iter = partes.into_iter().peekable();
    match iter.next() {
        Some(p) if p == "curl" || p.ends_with("/curl") => {}
        _ => return Err("O texto não começa com curl.".into()),
    }
    let mut r = modelo::nova_requisicao("Importada do cURL")
        .request
        .unwrap_or_default();
    r.method = String::new();
    r.url = String::new();
    r.headers.clear();
    r.query_params.clear();
    let mut dados: Vec<String> = Vec::new();
    // Só -d/--data/--data-binary/--data-ascii leem @arquivo; --data-raw e --json são literais
    let mut dado_le_arquivo = false;
    let mut form: Vec<CampoForm> = Vec::new();
    let mut usar_get = false;
    while let Some(p) = iter.next() {
        let mut valor = |nome: &str| {
            iter.next()
                .ok_or_else(|| format!("Falta o valor de {nome}."))
        };
        match p.as_str() {
            "-X" | "--request" => r.method = valor(&p)?.to_uppercase(),
            // -k: aceitar certificado inválido vira a opção TLS inseguro da requisição
            "-k" | "--insecure" => r.options.insecure_tls = Some(true),
            "-H" | "--header" => {
                let h = valor(&p)?;
                let (k, v) = h.split_once(':').unwrap_or((&h, ""));
                r.headers.push(modelo::par(k.trim(), v.trim()));
            }
            "-d" | "--data" | "--data-binary" | "--data-ascii" => {
                dados.push(valor(&p)?);
                dado_le_arquivo = dados.len() == 1;
            }
            "--data-raw" | "--data-urlencode" => {
                dados.push(valor(&p)?);
                dado_le_arquivo = false;
            }
            "--json" => {
                dados.push(valor(&p)?);
                r.headers
                    .push(modelo::par("Content-Type", "application/json"));
            }
            "-F" | "--form" | "--form-string" => {
                let f = valor(&p)?;
                let (k, v) = f.split_once('=').unwrap_or((&f, ""));
                let mut campo = CampoForm {
                    id: modelo::novo_id(),
                    key: k.into(),
                    value: v.into(),
                    enabled: true,
                    tipo: "text".into(),
                    ..Default::default()
                };
                if let Some(caminho) = v.strip_prefix('@').filter(|_| p != "--form-string") {
                    let caminho = caminho.split(';').next().unwrap_or(caminho).to_string();
                    let nome = crate::compartilhado::arquivo::nome_do_arquivo(&caminho).to_string();
                    campo.tipo = "file".into();
                    campo.value = String::new();
                    campo.file_info = Some(ArquivoEscolhido {
                        name: nome,
                        path: caminho,
                    });
                }
                form.push(campo);
            }
            "-u" | "--user" => {
                let u = valor(&p)?;
                let (usuario, senha) = u.split_once(':').unwrap_or((&u, ""));
                r.auth = Auth {
                    tipo: "basic".into(),
                    username: Some(usuario.into()),
                    password: Some(senha.into()),
                    ..Default::default()
                };
            }
            "-A" | "--user-agent" => r.headers.push(modelo::par("User-Agent", &valor(&p)?)),
            "-e" | "--referer" => r.headers.push(modelo::par("Referer", &valor(&p)?)),
            "-b" | "--cookie" => r.headers.push(modelo::par("Cookie", &valor(&p)?)),
            "--url" => r.url = valor(&p)?,
            "-G" | "--get" => usar_get = true,
            // Opções que não mudam a requisição (e as que levam valor)
            "-o" | "--output" | "-m" | "--max-time" | "--connect-timeout" | "-w"
            | "--write-out" | "--retry" => {
                let _ = valor(&p)?;
            }
            o if o.starts_with('-') => {}
            _ if r.url.is_empty() => r.url = p,
            _ => {}
        }
    }
    if r.url.is_empty() {
        return Err("O comando curl não tem URL.".into());
    }
    if let Some((esquema, _)) = r.url.split_once("://") {
        let esquema = esquema.to_ascii_lowercase();
        if !matches!(esquema.as_str(), "http" | "https" | "ws" | "wss") && !esquema.contains("{{") {
            // Só cita o esquema se for um nome válido (letras, números, + - .), nunca lixo colado
            let valido = esquema.len() <= 16
                && esquema.starts_with(|c: char| c.is_ascii_alphabetic())
                && esquema
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
            return Err(if valido {
                format!(
                    "O cURL usa {esquema}://; o AuraFetch só envia http://, https:// (e ws:// no WebSocket)."
                )
            } else {
                "A URL do cURL não começa com http:// ou https://.".into()
            });
        }
    }
    // Bearer no header vira a auth da requisição (o segredo fica fora da lista de headers)
    if let Some(i) = r
        .headers
        .iter()
        .position(|h| h.key.eq_ignore_ascii_case("authorization") && h.value.starts_with("Bearer "))
    {
        let token = r.headers.remove(i).value["Bearer ".len()..].to_string();
        r.auth = Auth {
            tipo: "bearer".into(),
            token: Some(token),
            ..Default::default()
        };
    }
    if usar_get && !dados.is_empty() {
        let junto = dados.join("&");
        r.url = format!(
            "{}{}{junto}",
            r.url,
            if r.url.contains('?') { '&' } else { '?' }
        );
        dados.clear();
    }
    separar_query(&mut r);
    // -d @arquivo (um só): o corpo é o arquivo, como no curl (o usuário colou o comando)
    let arquivo_do_corpo = match &dados[..] {
        [d] if dado_le_arquivo => d.strip_prefix('@').map(str::trim).filter(|c| !c.is_empty() && *c != "-").map(str::to_string),
        _ => None,
    };
    if !form.is_empty() {
        r.body_type = "form-data".into();
        r.form_data = form;
    } else if let Some(caminho) = arquivo_do_corpo {
        r.body_type = "binary".into();
        r.binary_file = Some(ArquivoEscolhido {
            name: crate::compartilhado::arquivo::nome_do_arquivo(&caminho).to_string(),
            path: caminho,
        });
    } else if !dados.is_empty() {
        let corpo = dados.join("&");
        let tipo = cabecalho(&r.headers, "content-type")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if tipo.contains("x-www-form-urlencoded")
            || (!tipo.contains("json")
                && serde_json::from_str::<Value>(&corpo).is_err()
                && corpo.contains('='))
        {
            r.body_type = "urlencoded".into();
            r.form_data = corpo
                .split('&')
                .map(|par| {
                    let (k, v) = par.split_once('=').unwrap_or((par, ""));
                    CampoForm {
                        id: modelo::novo_id(),
                        key: decodificar(k),
                        value: decodificar(v),
                        enabled: true,
                        tipo: "text".into(),
                        ..Default::default()
                    }
                })
                .collect();
        } else {
            r.body_type = "json".into();
            r.body = corpo;
        }
        r.headers.retain(|h| {
            !h.key.eq_ignore_ascii_case("content-type")
                || !(r.body_type == "urlencoded" || h.value.contains("json"))
        });
    }
    if r.method.is_empty() {
        r.method = if dados.is_empty() && r.form_data.is_empty() {
            "GET"
        } else {
            "POST"
        }
        .into();
    }
    r.name = nome_da_url(&r.url);
    Ok(r)
}

// Divide o texto em palavras como o shell (aspas simples, duplas, \ e quebra com \)
pub(super) fn palavras(texto: &str) -> Result<Vec<String>, String> {
    let mut saida = Vec::new();
    let mut atual = String::new();
    let mut tem = false;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                tem = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(x) => atual.push(x),
                        None => return Err("Aspas simples sem fechar no comando.".into()),
                    }
                }
            }
            '"' => {
                tem = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(x @ ('"' | '\\' | '$' | '`')) => atual.push(x),
                            Some('\n') => {}
                            Some(x) => {
                                atual.push('\\');
                                atual.push(x);
                            }
                            None => return Err("Aspas duplas sem fechar no comando.".into()),
                        },
                        Some(x) => atual.push(x),
                        None => return Err("Aspas duplas sem fechar no comando.".into()),
                    }
                }
            }
            // $'...' do bash (Chrome no Linux usa)
            '$' if chars.peek() == Some(&'\'') => {}
            '\\' => match chars.next() {
                Some('\n') | Some('\r') => {}
                Some(x) => {
                    tem = true;
                    atual.push(x);
                }
                None => {}
            },
            c if c.is_whitespace() => {
                if tem {
                    saida.push(std::mem::take(&mut atual));
                    tem = false;
                }
            }
            c => {
                tem = true;
                atual.push(c);
            }
        }
    }
    if tem {
        saida.push(atual);
    }
    Ok(saida)
}

// Tira a query da URL e põe nos Params (a URL fica só com o caminho)
pub(super) fn separar_query(r: &mut Requisicao) {
    let Some((base, query)) = r
        .url
        .split_once('?')
        .map(|(b, q)| (b.to_string(), q.to_string()))
    else {
        return;
    };
    r.url = base;
    r.query_params = query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            modelo::par(&decodificar(k), &decodificar(v))
        })
        .collect();
}

// Um nome curto a partir do fim do caminho ("v1/users"); a árvore já mostra o método
pub(super) fn nome_da_url(url: &str) -> String {
    let sem_esquema = url.split_once("://").map_or(url, |(_, r)| r);
    let caminho = sem_esquema
        .split_once('/')
        .map_or("", |(_, c)| c)
        .trim_end_matches('/');
    let fim: Vec<&str> = caminho.rsplit('/').take(2).collect();
    let fim: Vec<&str> = fim.into_iter().rev().collect();
    if fim.is_empty() || fim == [""] {
        sem_esquema.split('/').next().unwrap_or(url).to_string()
    } else {
        fim.join("/")
    }
}
// #endregion

#[cfg(test)]
mod testes_dados {
    use super::*;

    #[test]
    fn data_raw_e_literal_e_data_binary_le_arquivo() {
        let r = de_curl("curl http://h/x --data-raw @/tmp/a.txt").unwrap();
        assert_ne!(r.body_type, "binary");
        assert!(r.binary_file.is_none());
        let r = de_curl("curl http://h/x --data-binary @/tmp/a.txt").unwrap();
        assert_eq!(r.body_type, "binary");
        assert_eq!(r.binary_file.unwrap().path, "/tmp/a.txt");
    }
}
