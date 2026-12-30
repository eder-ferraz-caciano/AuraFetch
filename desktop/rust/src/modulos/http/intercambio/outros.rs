#[allow(unused_imports)]
use super::*;

// #region Insomnia
// Export do Insomnia (v4, JSON): workspaces, pastas (request_group), requisições e ambientes
pub(super) fn de_insomnia(v: &Value, avisos: &mut Vec<String>) -> Result<Vec<No>, String> {
    let recursos = v
        .get("resources")
        .and_then(Value::as_array)
        .ok_or("O export do Insomnia não tem resources.")?;
    let texto = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let filhos_de = |pai: String| -> Vec<&Value> {
        recursos
            .iter()
            .filter(|r| r.get("parentId").and_then(Value::as_str) == Some(pai.as_str()))
            .collect()
    };
    // Monta a árvore debaixo de um id (pastas e requisições)
    fn montar(
        pai: &str,
        recursos: &[Value],
        avisos: &mut Vec<String>,
        profundidade: usize,
    ) -> Vec<No> {
        if profundidade > 64 {
            return Vec::new();
        }
        let mut nos = Vec::new();
        // Na ordem do Insomnia (metaSortKey); sem ela, a ordem do arquivo
        let mut irmaos: Vec<&Value> = recursos
            .iter()
            .filter(|r| r.get("parentId").and_then(Value::as_str) == Some(pai))
            .collect();
        irmaos.sort_by(|a, b| {
            let chave = |r: &Value| r.get("metaSortKey").and_then(Value::as_f64).unwrap_or(f64::MAX);
            chave(a).total_cmp(&chave(b))
        });
        for r in irmaos {
            let id = r.get("_id").and_then(Value::as_str).unwrap_or("");
            match r.get("_type").and_then(Value::as_str) {
                Some("request_group") => {
                    let mut p = modelo::nova_pasta(
                        r.get("name").and_then(Value::as_str).unwrap_or("Pasta"),
                    );
                    p.children = Some(montar(id, recursos, avisos, profundidade + 1));
                    nos.push(p);
                }
                Some("request") => nos.push(requisicao_insomnia(r, avisos)),
                Some("grpc_request") | Some("websocket_request") => avisos.push(format!(
                    "\"{}\": requisição {} do Insomnia não importada.",
                    r.get("name").and_then(Value::as_str).unwrap_or("?"),
                    if r.get("_type").and_then(Value::as_str) == Some("grpc_request") {
                        "gRPC"
                    } else {
                        "WebSocket"
                    }
                )),
                _ => {}
            }
        }
        nos
    }
    let mut workspaces = Vec::new();
    for w in recursos
        .iter()
        .filter(|r| r.get("_type").and_then(Value::as_str) == Some("workspace"))
    {
        let id = texto(w, "_id");
        let mut no = modelo::novo_workspace(&texto(w, "name"));
        no.children = Some(montar(&id, recursos, avisos, 0));
        // Ambientes: o base (debaixo do workspace) e os sub-ambientes dele
        let mut ambientes = Vec::new();
        for base in filhos_de(id.clone())
            .into_iter()
            .filter(|r| texto(r, "_type") == "environment")
        {
            let base_vars = variaveis_insomnia(base.get("data"));
            let subs: Vec<&Value> = filhos_de(texto(base, "_id"))
                .into_iter()
                .filter(|r| texto(r, "_type") == "environment")
                .collect();
            if subs.is_empty() {
                ambientes.push(Ambiente { production: None,
                    id: modelo::novo_id(),
                    name: texto(base, "name"),
                    variables: base_vars.clone(),
                });
            }
            for s in subs {
                let mut vars = base_vars.clone();
                for x in variaveis_insomnia(s.get("data")) {
                    vars.retain(|b| b.key != x.key);
                    vars.push(x);
                }
                ambientes.push(Ambiente { production: None,
                    id: modelo::novo_id(),
                    name: texto(s, "name"),
                    variables: vars,
                });
            }
        }
        no.workspace_config = Some(ConfigWorkspace {
            active_environment_id: ambientes.first().map(|a| a.id.clone()),
            environments: ambientes,
            ..Default::default()
        });
        workspaces.push(no);
    }
    if workspaces.is_empty() {
        return Err("O export do Insomnia não tem workspace.".into());
    }
    Ok(workspaces)
}

// {{ _.base_url }} (Insomnia) → {{base_url}}
fn variavel_insomnia(texto: &str) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(i) = resto.find("{{") {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 2..];
        match depois.find("}}") {
            Some(f) => {
                let nome = depois[..f].trim();
                let nome = nome.strip_prefix("_.").unwrap_or(nome).trim();
                saida.push_str(&format!("{{{{{nome}}}}}"));
                resto = &depois[f + 2..];
            }
            None => {
                saida.push_str("{{");
                resto = depois;
            }
        }
    }
    saida.push_str(resto);
    saida
}

// O objeto `data` do ambiente vira variáveis (objetos aninhados viram a.b)
fn variaveis_insomnia(data: Option<&Value>) -> Vec<Variavel> {
    fn achatar(prefixo: &str, v: &Value, saida: &mut Vec<Variavel>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    let chave = if prefixo.is_empty() {
                        k.clone()
                    } else {
                        format!("{prefixo}.{k}")
                    };
                    achatar(&chave, x, saida);
                }
            }
            Value::String(s) => saida.push(Variavel { description: None,
                id: modelo::novo_id(),
                key: prefixo.to_string(),
                value: variavel_insomnia(s),
                secret: false,
            }),
            outro => saida.push(Variavel { description: None,
                id: modelo::novo_id(),
                key: prefixo.to_string(),
                value: outro.to_string(),
                secret: false,
            }),
        }
    }
    let mut saida = Vec::new();
    if let Some(d) = data {
        achatar("", d, &mut saida);
    }
    saida
}

// Uma requisição do Insomnia
fn requisicao_insomnia(r: &Value, avisos: &mut Vec<String>) -> No {
    let s = |v: &Value, k: &str| variavel_insomnia(v.get(k).and_then(Value::as_str).unwrap_or(""));
    let nome = r
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Requisição");
    let mut no = modelo::nova_requisicao(nome);
    let pares = |lista: Option<&Value>| -> Vec<Par> {
        lista
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .map(|h| Par {
                        id: modelo::novo_id(),
                        key: s(h, "name"),
                        value: s(h, "value"),
                        enabled: !h.get("disabled").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut req = Requisicao {
        name: nome.to_string(),
        method: r
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or("GET")
            .to_uppercase(),
        url: s(r, "url"),
        headers: pares(r.get("headers")),
        query_params: pares(r.get("parameters")),
        auth: Auth {
            tipo: "inherit".into(),
            ..Auth::default()
        },
        body_type: "none".into(),
        ..Requisicao::default()
    };
    if let Some(a) = r.get("authentication").filter(|a| a.get("type").is_some()) {
        req.auth = match a.get("type").and_then(Value::as_str).unwrap_or("") {
            "bearer" => Auth {
                tipo: "bearer".into(),
                token: Some(s(a, "token")),
                ..Auth::default()
            },
            "basic" => Auth {
                tipo: "basic".into(),
                username: Some(s(a, "username")),
                password: Some(s(a, "password")),
                ..Auth::default()
            },
            "apikey" => Auth {
                tipo: "apikey".into(),
                api_key_key: Some(s(a, "key")),
                api_key_value: Some(s(a, "value")),
                api_key_in: Some(
                    if a.get("addTo").and_then(Value::as_str) == Some("queryParams") {
                        "query"
                    } else {
                        "header"
                    }
                    .into(),
                ),
                ..Auth::default()
            },
            "oauth2" => Auth {
                tipo: "oauth2".into(),
                oauth2_config: Some(modelo::OAuth2 {
                    client_id: s(a, "clientId"),
                    client_secret: s(a, "clientSecret"),
                    access_token_url: s(a, "accessTokenUrl"),
                    auth_url: s(a, "authorizationUrl"),
                    scope: s(a, "scope"),
                    access_token: String::new(),
                }),
                ..Auth::default()
            },
            "none" => Auth::default(),
            outro => {
                avisos.push(format!(
                    "\"{nome}\": auth {} do Insomnia não suportada; ficou Nenhuma.",
                    crate::compartilhado::texto::valor(outro)
                ));
                Auth::default()
            }
        };
    }
    if let Some(b) = r.get("body") {
        let mime = b.get("mimeType").and_then(Value::as_str).unwrap_or("");
        let campos = || -> Vec<CampoForm> {
            b.get("params")
                .and_then(Value::as_array)
                .map(|l| {
                    l.iter()
                        .map(|p| {
                            let arquivo = p.get("type").and_then(Value::as_str) == Some("file");
                            let caminho = s(p, "fileName");
                            CampoForm {
                                id: modelo::novo_id(),
                                key: s(p, "name"),
                                value: if arquivo {
                                    String::new()
                                } else {
                                    s(p, "value")
                                },
                                tipo: if arquivo { "file" } else { "text" }.into(),
                                enabled: !p
                                    .get("disabled")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false),
                                file_info: arquivo.then(|| ArquivoEscolhido {
                                    name: std::path::Path::new(&caminho)
                                        .file_name()
                                        .map(|n| n.to_string_lossy().into_owned())
                                        .unwrap_or_default(),
                                    path: caminho.clone(),
                                }),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        match mime {
            "multipart/form-data" => {
                req.body_type = "form-data".into();
                req.form_data = campos();
            }
            "application/x-www-form-urlencoded" => {
                req.body_type = "urlencoded".into();
                req.form_data = campos();
            }
            "application/graphql" => {
                let g: Value = serde_json::from_str(&s(b, "text")).unwrap_or_default();
                req.body_type = "graphql".into();
                req.graphql_query = g.get("query").and_then(Value::as_str).map(str::to_string);
                req.graphql_variables = g.get("variables").map(|x| x.to_string());
            }
            "application/octet-stream" => {
                req.body_type = "binary".into();
                let caminho = s(b, "fileName");
                if !caminho.is_empty() {
                    req.binary_file = Some(ArquivoEscolhido {
                        name: std::path::Path::new(&caminho)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        path: caminho,
                    });
                }
            }
            m if m.contains("json") => {
                req.body_type = "json".into();
                req.body = s(b, "text");
            }
            m if m.contains("xml") => {
                req.body_type = "xml".into();
                req.body = s(b, "text");
            }
            "" if b.get("text").is_none() => {}
            _ => {
                req.body_type = "text".into();
                req.body = s(b, "text");
            }
        }
    }
    no.request = Some(Requisicao {
        id: no.id.clone(),
        ..req
    });
    no
}
// #endregion

// #region OpenAPI
// OpenAPI 3 ou Swagger 2 (JSON ou YAML): uma pasta por tag, uma requisição por operação,
// e o servidor na variável base_url do ambiente
pub(super) fn de_openapi(v: &Value, avisos: &mut Vec<String>) -> Result<No, String> {
    let swagger2 = v.get("swagger").is_some();
    let titulo = v
        .pointer("/info/title")
        .and_then(Value::as_str)
        .unwrap_or("API");
    let base = if swagger2 {
        let esquema = v
            .pointer("/schemes/0")
            .and_then(Value::as_str)
            .unwrap_or("https");
        match v.get("host").and_then(Value::as_str) {
            Some(h) => format!(
                "{esquema}://{h}{}",
                v.get("basePath").and_then(Value::as_str).unwrap_or("")
            ),
            None => String::new(),
        }
    } else {
        let url = v
            .pointer("/servers/0/url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        // Variáveis do servidor ({porta}) com o valor padrão
        let mut url = url;
        if let Some(vars) = v.pointer("/servers/0/variables").and_then(Value::as_object) {
            for (k, x) in vars {
                if let Some(d) = x.get("default").and_then(Value::as_str) {
                    url = url.replace(&format!("{{{k}}}"), d);
                }
            }
        }
        url
    };
    let base = base.trim_end_matches('/').to_string();
    if base.is_empty() {
        avisos.push("A API não diz o servidor: preencha base_url no ambiente.".into());
    }
    let paths = v
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("O OpenAPI não tem paths.")?;
    let mut pastas: Vec<No> = Vec::new();
    let mut soltas: Vec<No> = Vec::new();
    for (caminho, item) in paths {
        let comuns = item
            .get("parameters")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for metodo in ["get", "post", "put", "patch", "delete", "head", "options"] {
            let Some(op) = item.get(metodo) else {
                continue;
            };
            let nome = op
                .get("summary")
                .or_else(|| op.get("operationId"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| format!("{} {caminho}", metodo.to_uppercase()));
            let mut no = modelo::nova_requisicao(&nome);
            let mut req = Requisicao {
                id: no.id.clone(),
                name: nome.clone(),
                method: metodo.to_uppercase(),
                url: format!("{{{{base_url}}}}{caminho}"),
                auth: Auth {
                    tipo: "inherit".into(),
                    ..Auth::default()
                },
                body_type: "none".into(),
                ..Requisicao::default()
            };
            let parametros = comuns.iter().chain(
                op.get("parameters")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten(),
            );
            for p in parametros {
                let p = resolver(v, p);
                let nome = p
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let exemplo = p
                    .get("example")
                    .or_else(|| p.pointer("/schema/example"))
                    .or_else(|| p.pointer("/schema/default"))
                    .or_else(|| p.get("default"))
                    .map(valor_texto)
                    .unwrap_or_default();
                let obrigatorio = p.get("required").and_then(Value::as_bool).unwrap_or(false);
                let par = Par {
                    id: modelo::novo_id(),
                    key: nome.clone(),
                    value: exemplo.clone(),
                    enabled: obrigatorio,
                };
                match p.get("in").and_then(Value::as_str) {
                    Some("path") => req.params.push(Par {
                        enabled: true,
                        ..par
                    }),
                    Some("query") => req.query_params.push(par),
                    Some("header") => req.headers.push(Par {
                        enabled: true,
                        ..par
                    }),
                    Some("body") if swagger2 => {
                        req.body_type = "json".into();
                        req.body = exemplo_de(v, p.get("schema"), 0);
                    }
                    Some("formData") if swagger2 => {
                        req.body_type = "form-data".into();
                        let arquivo = p.get("type").and_then(Value::as_str) == Some("file");
                        req.form_data.push(campo(&nome, arquivo));
                    }
                    _ => {}
                }
            }
            if let Some(conteudo) = op
                .pointer("/requestBody/content")
                .and_then(Value::as_object)
            {
                if let Some(c) = conteudo
                    .iter()
                    .find(|(t, _)| t.contains("json"))
                    .map(|(_, c)| c)
                {
                    req.body_type = "json".into();
                    req.body = c
                        .get("example")
                        .map(|e| serde_json::to_string_pretty(e).unwrap_or_default())
                        .unwrap_or_else(|| exemplo_de(v, c.get("schema"), 0));
                } else if let Some((tipo, c)) = conteudo
                    .iter()
                    .find(|(t, _)| t.contains("multipart") || t.contains("urlencoded"))
                {
                    req.body_type = if tipo.contains("multipart") {
                        "form-data"
                    } else {
                        "urlencoded"
                    }
                    .into();
                    let esquema = c.get("schema").map(|s| resolver(v, s)).unwrap_or_default();
                    if let Some(props) = esquema.get("properties").and_then(Value::as_object) {
                        for (k, p) in props {
                            let p = resolver(v, p);
                            let arquivo = p.get("format").and_then(Value::as_str) == Some("binary")
                                || p.pointer("/items/format").and_then(Value::as_str)
                                    == Some("binary");
                            req.form_data.push(campo(k, arquivo));
                        }
                    }
                } else if conteudo.contains_key("application/octet-stream") {
                    req.body_type = "binary".into();
                } else if let Some((_, c)) = conteudo.iter().find(|(t, _)| t.contains("xml")) {
                    req.body_type = "xml".into();
                    req.body = c.get("example").map(valor_texto).unwrap_or_default();
                }
            }
            if !req.body.is_empty() || req.body_type == "json" {
                if !req
                    .headers
                    .iter()
                    .any(|h| h.key.eq_ignore_ascii_case("content-type"))
                {
                    req.headers
                        .push(modelo::par("Content-Type", "application/json"));
                }
            }
            req.headers.push(modelo::par("Accept", "application/json"));
            no.request = Some(req);
            match op.pointer("/tags/0").and_then(Value::as_str) {
                Some(tag) => match pastas.iter_mut().find(|p| p.name == tag) {
                    Some(p) => p.children.get_or_insert_with(Vec::new).push(no),
                    None => {
                        let mut p = modelo::nova_pasta(tag);
                        p.children = Some(vec![no]);
                        pastas.push(p);
                    }
                },
                None => soltas.push(no),
            }
        }
    }
    let mut w = modelo::novo_workspace(titulo);
    pastas.extend(soltas);
    w.children = Some(pastas);
    let ambiente = Ambiente { production: None,
        id: modelo::novo_id(),
        name: titulo.to_string(),
        variables: vec![Variavel { description: None,
            id: modelo::novo_id(),
            key: "base_url".into(),
            value: base,
            secret: false,
        }],
    };
    w.workspace_config = Some(ConfigWorkspace {
        active_environment_id: Some(ambiente.id.clone()),
        environments: vec![ambiente],
        ..Default::default()
    });
    Ok(w)
}

// Um campo de formulário (texto ou arquivo a escolher)
fn campo(nome: &str, arquivo: bool) -> CampoForm {
    CampoForm {
        id: modelo::novo_id(),
        key: nome.to_string(),
        value: String::new(),
        tipo: if arquivo { "file" } else { "text" }.into(),
        enabled: true,
        file_info: None,
    }
}

// Segue um $ref local (#/components/schemas/X); de fora do arquivo fica como está
fn resolver(raiz: &Value, v: &Value) -> Value {
    let mut atual = v.clone();
    for _ in 0..16 {
        match atual.get("$ref").and_then(Value::as_str) {
            Some(r) if r.starts_with("#/") => match raiz.pointer(&r[1..]) {
                Some(x) => atual = x.clone(),
                None => break,
            },
            _ => break,
        }
    }
    atual
}

// Um exemplo JSON a partir do schema (example, default, ou um valor do tipo)
fn exemplo_de(raiz: &Value, esquema: Option<&Value>, profundidade: usize) -> String {
    fn gerar(raiz: &Value, s: &Value, n: usize) -> Value {
        let s = resolver(raiz, s);
        if let Some(e) = s.get("example").or_else(|| s.get("default")) {
            return e.clone();
        }
        if n > 8 {
            return Value::Null;
        }
        match s.get("type").and_then(Value::as_str) {
            Some("object") | None if s.get("properties").is_some() => {
                let mut m = Map::new();
                if let Some(p) = s.get("properties").and_then(Value::as_object) {
                    for (k, x) in p {
                        m.insert(k.clone(), gerar(raiz, x, n + 1));
                    }
                }
                Value::Object(m)
            }
            Some("array") => Value::Array(
                s.get("items")
                    .map(|i| vec![gerar(raiz, i, n + 1)])
                    .unwrap_or_default(),
            ),
            Some("integer") | Some("number") => Value::from(0),
            Some("boolean") => Value::Bool(false),
            Some("string") => Value::String(
                s.get("enum")
                    .and_then(|e| e.get(0))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ),
            _ => Value::Object(Map::new()),
        }
    }
    match esquema {
        Some(s) => serde_json::to_string_pretty(&gerar(raiz, s, profundidade)).unwrap_or_default(),
        None => String::new(),
    }
}

// Um valor JSON como texto (string sem aspas)
fn valor_texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    }
}
// #endregion
