//! Criar casos depressa: de um OpenAPI/Swagger (um caso por operação, com o status e o
//! esquema da resposta), de uma coleção Postman/Insomnia, de um curl, ou de uma resposta
//! real ("transformar em teste": o status, o tempo e o esquema inferido do JSON).

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::suite::{CampoMultipart, Caso, Espera, Pedido, Suite};
use crate::modulos::http::modelo::{No, Requisicao};

// #region OpenAPI / Swagger
// Uma suíte com um caso por operação, na ordem da spec; a base vira a variável {{base}}
pub fn de_openapi(texto: &str) -> Result<Suite, String> {
    let doc: Value = serde_yaml::from_str(texto.strip_prefix('\u{feff}').unwrap_or(texto))
        .map_err(|e| {
            format!(
                "OpenAPI: não li o arquivo ({})",
                super::suite::traduzir_erro_yaml(&e.to_string())
            )
        })?;
    let versao = doc
        .get("openapi")
        .or_else(|| doc.get("swagger"))
        .and_then(Value::as_str);
    let Some(versao) = versao else {
        return Err("Não é um OpenAPI/Swagger (falta o campo openapi ou swagger).".into());
    };
    let caminhos = doc
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("O OpenAPI não tem paths.")?;
    let mut suite = Suite {
        nome: doc
            .pointer("/info/title")
            .and_then(Value::as_str)
            .unwrap_or("API")
            .to_string(),
        ..Default::default()
    };
    suite
        .variaveis
        .insert("base".into(), base_do_openapi(&doc, versao));
    let mut casos = Vec::new();
    for (rota, item) in caminhos {
        let Some(item) = item.as_object() else {
            continue;
        };
        for metodo in ["get", "post", "put", "patch", "delete"] {
            let Some(op) = item.get(metodo) else { continue };
            for p in parametros(&doc, rota, op) {
                if p.get("in").and_then(Value::as_str) == Some("path")
                    && let Some(nome) = p.get("name").and_then(Value::as_str)
                    && let Some(valor) = exemplo_do_parametro(&doc, &p)
                {
                    suite.variaveis.entry(nome.to_string()).or_insert(valor);
                }
            }
            casos.push(caso_da_operacao(&doc, rota, metodo, op, versao));
        }
    }
    // Na ordem da spec (QA r7: ordenar por método e URL embaralhava o que o autor organizou)
    let mut usados = std::collections::HashSet::new();
    for mut c in casos {
        // Nomes únicos (operationId repetido ou ausente)
        let base = c.nome.clone();
        let mut n = 2;
        while !usados.insert(c.nome.clone()) {
            c.nome = format!("{base} ({n})");
            n += 1;
        }
        suite.casos.push(c);
    }
    if suite.casos.is_empty() {
        return Err("O OpenAPI não tem operações (get/post/put/patch/delete).".into());
    }
    Ok(suite)
}

// A URL base: servers[0] (3.x) ou host + basePath (2.0)
fn base_do_openapi(doc: &Value, versao: &str) -> String {
    if versao.starts_with('2') {
        let esquema = doc
            .pointer("/schemes/0")
            .and_then(Value::as_str)
            .unwrap_or("http");
        let host = doc
            .get("host")
            .and_then(Value::as_str)
            .unwrap_or("localhost");
        let base = doc.get("basePath").and_then(Value::as_str).unwrap_or("");
        return format!("{esquema}://{host}{}", base.trim_end_matches('/'));
    }
    doc.pointer("/servers/0/url")
        .and_then(Value::as_str)
        .unwrap_or("http://localhost")
        .trim_end_matches('/')
        .to_string()
}

// Um caso de uma operação: parâmetros de caminho viram {{variaveis}}, o status é o
// primeiro 2xx documentado e o esquema é o da resposta JSON
fn caso_da_operacao(doc: &Value, rota: &str, metodo: &str, op: &Value, versao: &str) -> Caso {
    let nome = op
        .get("summary")
        .or_else(|| op.get("operationId"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("{} {rota}", metodo.to_uppercase()));
    let url = format!("{{{{base}}}}{}", rota.replace('{', "{{").replace('}', "}}"));
    let mut espera = Espera::default();
    let respostas = op.get("responses").and_then(Value::as_object);
    let sucesso = respostas.and_then(|r| r.iter().find(|(k, _)| k.starts_with('2')));
    if let Some((codigo, resposta)) = sucesso {
        espera.status = codigo
            .parse::<u16>()
            .ok()
            .map(|n| json!(n))
            .or(Some(json!("2xx")));
        let esquema = if versao.starts_with('2') {
            resposta.get("schema")
        } else {
            resposta.pointer("/content/application~1json/schema")
        };
        if let Some(e) = esquema {
            espera.esquema = Some(resolver_refs(doc, e, 0));
        }
    } else {
        espera.status = Some(json!("2xx"));
    }
    let mut pedido = Pedido {
        metodo: metodo.to_uppercase(),
        url,
        ..Default::default()
    };
    // Parâmetros de query e de header entram no caso (com o exemplo, ou como {{variavel}})
    for p in parametros(doc, rota, op) {
        let Some(nome) = p.get("name").and_then(Value::as_str) else {
            continue;
        };
        let valor = || {
            exemplo_do_parametro(doc, &p).unwrap_or_else(|| {
                format!("{{{{{}}}}}", nome.to_ascii_lowercase().replace('-', "_"))
            })
        };
        match p.get("in").and_then(Value::as_str) {
            Some("query") => {
                pedido.query.insert(nome.to_string(), valor());
            }
            Some("header") => {
                pedido.headers.insert(nome.to_string(), valor());
            }
            _ => {}
        }
    }
    let exemplo = op
        .pointer("/requestBody/content/application~1json/example")
        .or_else(|| op.pointer("/requestBody/content/application~1json/schema/example"));
    if let Some(e) = exemplo {
        pedido.corpo = Some(e.clone());
    } else if let Some(e) = op.pointer("/requestBody/content/application~1json/schema") {
        pedido.corpo = Some(exemplo_do_esquema(&resolver_refs(doc, e, 0), 0));
    }
    let seguranca = op.get("security").or_else(|| doc.get("security"));
    if seguranca
        .and_then(Value::as_array)
        .is_some_and(|l| !l.is_empty())
    {
        pedido
            .headers
            .insert("Authorization".into(), "Bearer {{token}}".into());
    }
    Caso {
        nome,
        pedido,
        espera,
        ..Default::default()
    }
}

// Os parâmetros da operação e os do caminho (os da operação vencem), com $ref resolvido
fn parametros(doc: &Value, rota: &str, op: &Value) -> Vec<Value> {
    let do_caminho = doc
        .pointer(&format!(
            "/paths/{}/parameters",
            rota.replace('~', "~0").replace('/', "~1")
        ))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let da_operacao = op
        .get("parameters")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut lista: Vec<Value> = Vec::new();
    for p in da_operacao.iter().chain(do_caminho.iter()) {
        let p = resolver_refs(doc, p, 0);
        let chave = (p.get("name").cloned(), p.get("in").cloned());
        if !lista
            .iter()
            .any(|x| (x.get("name").cloned(), x.get("in").cloned()) == chave)
        {
            lista.push(p);
        }
    }
    lista
}

// O valor de exemplo de um parâmetro (example, schema.example, default ou o 1º enum)
fn exemplo_do_parametro(doc: &Value, p: &Value) -> Option<String> {
    let esquema = p
        .get("schema")
        .map(|e| resolver_refs(doc, e, 0))
        .unwrap_or_else(|| p.clone());
    let v = p
        .get("example")
        .or_else(|| esquema.get("example"))
        .or_else(|| esquema.get("default"))
        .or_else(|| esquema.get("enum").and_then(|l| l.get(0)))?;
    Some(match v {
        Value::String(t) => t.clone(),
        outro => outro.to_string(),
    })
}

// Troca os $ref locais (#/components/schemas/X, #/definitions/X) pelo esquema (até 8 níveis)
fn resolver_refs(doc: &Value, e: &Value, nivel: usize) -> Value {
    if nivel > 8 {
        return json!({});
    }
    match e {
        Value::Object(m) => {
            if let Some(r) = m.get("$ref").and_then(Value::as_str)
                && let Some(alvo) = r.strip_prefix('#').and_then(|p| doc.pointer(p))
            {
                return resolver_refs(doc, alvo, nivel + 1);
            }
            Value::Object(
                m.iter()
                    .map(|(k, v)| (k.clone(), resolver_refs(doc, v, nivel + 1)))
                    .collect(),
            )
        }
        Value::Array(l) => {
            Value::Array(l.iter().map(|v| resolver_refs(doc, v, nivel + 1)).collect())
        }
        outro => outro.clone(),
    }
}

// Um corpo de exemplo a partir do esquema (para o caso já sair enviável)
fn exemplo_do_esquema(e: &Value, nivel: usize) -> Value {
    if nivel > 6 {
        return Value::Null;
    }
    if let Some(x) = e.get("example").or_else(|| e.get("default")) {
        return x.clone();
    }
    if let Some(Value::Array(l)) = e.get("enum")
        && let Some(p) = l.first()
    {
        return p.clone();
    }
    match e.get("type").and_then(Value::as_str) {
        Some("object") | None if e.get("properties").is_some() => {
            let props = e
                .get("properties")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            Value::Object(
                props
                    .iter()
                    .map(|(k, v)| (k.clone(), exemplo_do_esquema(v, nivel + 1)))
                    .collect(),
            )
        }
        Some("array") => json!([exemplo_do_esquema(
            e.get("items").unwrap_or(&json!({})),
            nivel + 1
        )]),
        Some("integer") | Some("number") => json!(1),
        Some("boolean") => json!(true),
        Some("string") => json!(match e.get("format").and_then(Value::as_str) {
            Some("email") => "teste@exemplo.dev",
            Some("date") => "2026-01-01",
            Some("date-time") => "2026-01-01T00:00:00Z",
            Some("uuid") => "00000000-0000-4000-8000-000000000000",
            _ => "texto",
        }),
        _ => Value::Null,
    }
}
// #endregion

// #region Postman / Insomnia / curl
// Uma suíte por coleção: cada requisição vira um caso (status 2xx por padrão)
pub fn de_colecao(texto: &str) -> Result<Suite, String> {
    de_colecao_com_avisos(texto).map(|(s, _)| s)
}

// O aviso de corpo binário: a suíte não tem esse tipo de corpo
fn aviso_binario(nome: &str) -> String {
    format!("O corpo de \"{nome}\" é um arquivo e não foi levado: o caso vai sem corpo.")
}

// Os avisos dos corpos binários de uma árvore
fn avisos_binarios(no: &No, avisos: &mut Vec<String>) {
    if no.request.as_ref().is_some_and(|r| r.body_type == "binary") {
        avisos.push(aviso_binario(&no.name));
    }
    for filho in no.children.iter().flatten() {
        avisos_binarios(filho, avisos);
    }
}

// Como `de_colecao`, com o que a importação deixou de fora (arquivos do disco, proxy, scripts...)
fn de_colecao_com_avisos(texto: &str) -> Result<(Suite, Vec<String>), String> {
    let bruto: Option<Value> =
        serde_json::from_str(texto.strip_prefix('\u{feff}').unwrap_or(texto)).ok();
    if let Some(v) = &bruto
        && v.get("__export_format").is_some()
    {
        return de_insomnia(v).map(|s| (s, Vec::new()));
    }
    let importado = crate::modulos::http::intercambio::importar(texto)?;
    let mut suite = Suite::default();
    let mut avisos = importado.avisos.clone();
    for w in &importado.workspaces {
        avisos_binarios(w, &mut avisos);
        if suite.nome.is_empty() {
            suite.nome = w.name.clone();
        }
        juntar_requisicoes(w, "", &mut suite.casos);
    }
    for g in &importado.globais {
        suite.variaveis.insert(g.key.clone(), g.value.clone());
    }
    // O bloco "variable" da coleção do Postman ({{base}} e afins)
    for var in bruto
        .as_ref()
        .and_then(|v| v.get("variable"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(k) = var.get("key").and_then(Value::as_str)
            && var.get("disabled").and_then(Value::as_bool) != Some(true)
        {
            let valor = match var.get("value") {
                Some(Value::String(t)) => t.clone(),
                Some(Value::Null) | None => String::new(),
                Some(outro) => outro.to_string(),
            };
            suite.variaveis.insert(k.to_string(), valor);
        }
    }
    if suite.casos.is_empty() {
        return Err("A coleção não tem requisições HTTP.".into());
    }
    Ok((suite, avisos))
}

// Desce a árvore juntando as requisições (o nome leva a pasta: "Animais / Listar")
fn juntar_requisicoes(no: &No, prefixo: &str, casos: &mut Vec<Caso>) {
    for filho in no.children.iter().flatten() {
        let nome = if prefixo.is_empty() {
            filho.name.clone()
        } else {
            format!("{prefixo} / {}", filho.name)
        };
        if let Some(r) = &filho.request
            && r.method != "WS"
        {
            let mut c = de_requisicao(r);
            c.nome = nome.clone();
            let base = c.nome.clone();
            let mut n = 2;
            while casos.iter().any(|x| x.nome == c.nome) {
                c.nome = format!("{base} ({n})");
                n += 1;
            }
            casos.push(c);
        }
        if filho.children.is_some() {
            juntar_requisicoes(filho, &nome, casos);
        }
    }
}

// Export do Insomnia v4: os recursos se ligam por parentId (pastas = request_group); os
// ambientes viram variáveis; {{ _.nome }} vira {{nome}}
fn de_insomnia(v: &Value) -> Result<Suite, String> {
    let formato = v
        .get("__export_format")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if formato != 4 {
        return Err(format!(
            "Export do Insomnia no formato {formato}: só o formato 4 é aceito (Insomnia → Export Data → Insomnia v4 JSON)."
        ));
    }
    let recursos = v
        .get("resources")
        .and_then(Value::as_array)
        .ok_or("O export do Insomnia não tem resources.")?;
    let campo = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let por_id: std::collections::HashMap<String, &Value> =
        recursos.iter().map(|r| (campo(r, "_id"), r)).collect();
    let var = |t: &str| {
        regex::Regex::new(r"\{\{\s*_\.([A-Za-z0-9_\-]+)\s*\}\}")
            .expect("regex")
            .replace_all(t, "{{$1}}")
            .into_owned()
    };
    let mut suite = Suite::default();
    for r in recursos {
        match campo(r, "_type").as_str() {
            "workspace" if suite.nome.is_empty() => suite.nome = campo(r, "name"),
            "environment" => {
                for (k, x) in r
                    .get("data")
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                {
                    let valor = match x {
                        Value::String(t) => var(t),
                        outro => outro.to_string(),
                    };
                    suite.variaveis.insert(k.clone(), valor);
                }
            }
            _ => {}
        }
    }
    for r in recursos.iter().filter(|r| campo(r, "_type") == "request") {
        // O nome leva as pastas: "Animais / Listar"
        let mut nomes = vec![campo(r, "name")];
        let mut pai = campo(r, "parentId");
        let mut voltas = 0;
        while let Some(p) = por_id.get(&pai) {
            if campo(p, "_type") != "request_group" || voltas > 20 {
                break;
            }
            nomes.insert(0, campo(p, "name"));
            pai = campo(p, "parentId");
            voltas += 1;
        }
        let mut pedido = Pedido {
            metodo: campo(r, "method").to_uppercase(),
            url: var(&campo(r, "url")),
            ..Default::default()
        };
        if pedido.metodo.is_empty() {
            pedido.metodo = "GET".into();
        }
        for h in r
            .get("headers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if h.get("disabled").and_then(Value::as_bool) != Some(true)
                && !campo(h, "name").is_empty()
            {
                pedido
                    .headers
                    .insert(campo(h, "name"), var(&campo(h, "value")));
            }
        }
        for q in r
            .get("parameters")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if q.get("disabled").and_then(Value::as_bool) != Some(true)
                && !campo(q, "name").is_empty()
            {
                pedido
                    .query
                    .insert(campo(q, "name"), var(&campo(q, "value")));
            }
        }
        if let Some(a) = r.get("authentication") {
            match campo(a, "type").as_str() {
                "bearer" => {
                    pedido.headers.insert(
                        "Authorization".into(),
                        format!("Bearer {}", var(&campo(a, "token"))),
                    );
                }
                "basic" => {
                    use base64::Engine;
                    let par = format!("{}:{}", campo(a, "username"), campo(a, "password"));
                    pedido.headers.insert(
                        "Authorization".into(),
                        format!(
                            "Basic {}",
                            base64::engine::general_purpose::STANDARD.encode(par)
                        ),
                    );
                }
                _ => {}
            }
        }
        if let Some(b) = r.get("body") {
            let tipo = campo(b, "mimeType");
            if tipo.contains("x-www-form-urlencoded") {
                let texto: Vec<String> = b
                    .get("params")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|p| p.get("disabled").and_then(Value::as_bool) != Some(true))
                    .map(|p| {
                        format!(
                            "{}={}",
                            form_com_variaveis(&var(&campo(p, "name"))),
                            form_com_variaveis(&var(&campo(p, "value")))
                        )
                    })
                    .collect();
                pedido.corpo = Some(Value::String(texto.join("&")));
                pedido.headers.entry("Content-Type".into()).or_insert(tipo);
            } else if !campo(b, "text").is_empty() {
                let t = var(&campo(b, "text"));
                pedido.corpo = Some(if tipo.contains("json") {
                    serde_json::from_str(&t).unwrap_or(Value::String(t))
                } else {
                    Value::String(t)
                });
                if !tipo.is_empty() {
                    pedido.headers.entry("Content-Type".into()).or_insert(tipo);
                }
            }
        }
        let mut c = Caso {
            nome: nomes.join(" / "),
            pedido,
            espera: Espera {
                status: Some(json!("2xx")),
                ..Default::default()
            },
            ..Default::default()
        };
        let base = c.nome.clone();
        let mut n = 2;
        while suite.casos.iter().any(|x| x.nome == c.nome) {
            c.nome = format!("{base} ({n})");
            n += 1;
        }
        suite.casos.push(c);
    }
    if suite.casos.is_empty() {
        return Err("O export do Insomnia não tem requisições (_type: request).".into());
    }
    Ok(suite)
}

// #region Importar (tela)
// Converte o arquivo (curl, OpenAPI, Postman, Insomnia), troca os segredos por variáveis e diz
// o que falta preencher para a suíte rodar
pub fn importar(texto: &str) -> Result<(Suite, Vec<String>), String> {
    let t = texto.trim_start_matches('\u{feff}').trim_start();
    // QA r7: o vazio dizia "não é um JSON válido (linha 1, coluna 1)"
    if t.is_empty() {
        return Err("O arquivo está vazio.".into());
    }
    let mut avisos = Vec::new();
    let mut suite = if t.starts_with("curl") {
        let caso = de_curl(t)?;
        if crate::modulos::http::intercambio::de_curl(t).is_ok_and(|r| r.body_type == "binary") {
            avisos.push(aviso_binario(&caso.nome));
        }
        Suite {
            nome: "Importada do curl".into(),
            casos: vec![caso],
            ..Default::default()
        }
    } else {
        match de_openapi(texto) {
            Ok(s) => s,
            Err(o) => {
                let (suite, da_colecao) = de_colecao_com_avisos(texto).map_err(|e| {
                    if o.contains("Não é um OpenAPI") {
                        e
                    } else {
                        o
                    }
                })?;
                avisos = da_colecao;
                suite
            }
        }
    };
    if suite.casos.is_empty() {
        return Err("O arquivo não tem requisições para virar casos.".into());
    }
    let mut trocados = Vec::new();
    // Variável de nome secreto com valor literal (variable do Postman, ambiente do Insomnia) sai
    // da suíte: vira placeholder a preencher pelo chaveiro (QA r4). Os nomes ficam reservados.
    let mut usados: BTreeMap<String, String> = BTreeMap::new();
    let mut tirar =
        |mapa: &mut BTreeMap<String, String>, onde: &str, trocados: &mut Vec<String>| {
            for (nome, valor) in mapa.iter() {
                usados
                    .entry(nome.to_ascii_lowercase())
                    .or_insert_with(|| valor.clone());
            }
            mapa.retain(|nome, valor| {
                let segredo = super::variaveis::nome_secreto(nome)
                    && !valor.trim().is_empty()
                    && !valor.contains("{{")
                    && !valor.starts_with("chaveiro:");
                if segredo {
                    trocados.push(format!("{onde}{nome} → {{{{{nome}}}}} (sem valor)"));
                }
                !segredo
            });
        };
    tirar(&mut suite.variaveis, "variaveis.", &mut trocados);
    for (amb, mapa) in suite.ambientes.iter_mut() {
        tirar(mapa, &format!("ambientes.{amb}."), &mut trocados);
    }
    for c in suite.casos.iter_mut() {
        // Corpo de texto que é JSON vira JSON (o Postman guarda o raw como texto)
        if let Some(Value::String(t)) = &c.pedido.corpo
            && (t.trim_start().starts_with('{') || t.trim_start().starts_with('['))
            && let Ok(v) = serde_json::from_str::<Value>(t)
        {
            c.pedido.corpo = Some(v);
        }
        for t in proteger_segredos_em(c, &mut usados) {
            trocados.push(format!("{} ({})", t, c.nome));
        }
    }
    if !trocados.is_empty() {
        avisos.push(format!(
            "Segredos trocados por variáveis: {}.",
            trocados.join(", ")
        ));
    }
    let faltando = variaveis_sem_valor(&suite);
    if !faltando.is_empty() {
        let (segredos, comuns): (Vec<&String>, Vec<&String>) = faltando
            .iter()
            .partition(|n| super::variaveis::nome_secreto(n));
        let mut partes = Vec::new();
        if !comuns.is_empty() {
            partes.push(format!(
                "defina em variaveis: {}",
                comuns
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !segredos.is_empty() {
            partes.push(format!(
                "guarde no chaveiro e use chaveiro:NOME num ambiente: {}",
                segredos
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let texto = format!("Falta preencher para rodar — {}.", partes.join("; "));
        suite.descricao = texto.clone();
        avisos.push(texto);
    }
    Ok((suite, avisos))
}

// As {{variaveis}} usadas nos pedidos que a suíte não define (nem extrai, nem são dinâmicas)
pub fn variaveis_sem_valor(suite: &Suite) -> Vec<String> {
    let mut definidas: std::collections::BTreeSet<String> =
        suite.variaveis.keys().cloned().collect();
    for a in suite.ambientes.values() {
        definidas.extend(a.keys().cloned());
    }
    let todos: Vec<&Caso> = suite
        .antes
        .iter()
        .chain(&suite.casos)
        .chain(&suite.depois)
        .collect();
    for c in &todos {
        definidas.extend(c.extrair.keys().cloned());
    }
    let padrao = regex::Regex::new(r"\{\{\s*([^{}\s$][^{}]*?)\s*\}\}").expect("regex");
    let mut faltando = std::collections::BTreeSet::new();
    for c in &todos {
        let texto = serde_json::to_string(&c.pedido).unwrap_or_default();
        for m in padrao.captures_iter(&texto) {
            if !definidas.contains(&m[1]) {
                faltando.insert(m[1].to_string());
            }
        }
    }
    faltando.into_iter().collect()
}
// #endregion

// Um caso a partir de um comando curl
pub fn de_curl(texto: &str) -> Result<Caso, String> {
    let r = crate::modulos::http::intercambio::de_curl(texto)?;
    let mut c = de_requisicao(&r);
    c.nome = format!("{} {}", c.pedido.metodo, caminho_da_url(&c.pedido.url));
    Ok(c)
}

// Um caso a partir de uma requisição do AuraFetch (headers ativos, query, corpo, auth)
pub fn de_requisicao(r: &Requisicao) -> Caso {
    let mut headers = BTreeMap::new();
    for h in r
        .headers
        .iter()
        .filter(|h| h.enabled && !h.key.trim().is_empty())
    {
        headers.insert(h.key.trim().to_string(), h.value.clone());
    }
    match r.auth.tipo.as_str() {
        "bearer" => {
            headers.insert(
                "Authorization".into(),
                // O token nunca vai literal para a suíte (ela vai para o git)
                "Bearer {{token}}".into(),
            );
        }
        "basic" => {
            headers.insert("Authorization".into(), "Basic {{basic}}".into());
        }
        _ => {}
    }
    let mut query = BTreeMap::new();
    for q in r
        .query_params
        .iter()
        .filter(|q| q.enabled && !q.key.trim().is_empty())
    {
        query.insert(q.key.trim().to_string(), q.value.clone());
    }
    // O corpo que a tela de fato envia, pelo tipo escolhido (QA r3: o form ficava de fora)
    let campos_form = || {
        r.form_data
            .iter()
            .filter(|f| f.enabled && !f.key.is_empty() && f.tipo != "file")
            .map(|f| {
                format!(
                    "{}={}",
                    form_com_variaveis(&f.key),
                    form_com_variaveis(&f.value)
                )
            })
            .collect::<Vec<_>>()
            .join("&")
    };
    let multipart: Vec<CampoMultipart> = if r.body_type == "form-data" {
        headers.retain(|k, _| !k.eq_ignore_ascii_case("content-type"));
        r.form_data
            .iter()
            .filter(|f| f.enabled && !f.key.is_empty())
            .map(|f| match f.tipo.as_str() {
                "file" => CampoMultipart {
                    nome: f.key.clone(),
                    valor: None,
                    arquivo: Some(
                        f.file_info
                            .as_ref()
                            .map(|i| i.path.clone())
                            .unwrap_or_default(),
                    ),
                },
                _ => CampoMultipart {
                    nome: f.key.clone(),
                    valor: Some(f.value.clone()),
                    arquivo: None,
                },
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut tipo_padrao = None;
    let corpo = match r.body_type.as_str() {
        "none" | "ws" | "binary" => None,
        "urlencoded" => {
            tipo_padrao = Some("application/x-www-form-urlencoded");
            let texto = campos_form();
            (!texto.is_empty()).then_some(Value::String(texto))
        }
        // Multipart de verdade: texto e arquivo (QA r4: o arquivo sumia)
        "form-data" => None,
        "graphql" => Some(json!({
            "query": r.graphql_query.clone().unwrap_or_default(),
            "variables": r
                .graphql_variables
                .as_deref()
                .and_then(|t| serde_json::from_str::<Value>(t).ok())
                .unwrap_or_else(|| json!({})),
        })),
        _ if r.body.trim().is_empty() => None,
        "json" => {
            Some(serde_json::from_str(&r.body).unwrap_or_else(|_| Value::String(r.body.clone())))
        }
        _ => Some(Value::String(r.body.clone())),
    };
    if let Some(t) = tipo_padrao
        && !headers
            .keys()
            .any(|k| k.eq_ignore_ascii_case("content-type"))
    {
        headers.insert("Content-Type".into(), t.into());
    }
    Caso {
        nome: r.name.clone(),
        pedido: Pedido {
            metodo: if r.method.is_empty() {
                "GET".into()
            } else {
                r.method.to_uppercase()
            },
            url: r.url.clone(),
            headers,
            query,
            corpo,
            multipart,
            prazo_ms: None,
        },
        espera: Espera {
            status: Some(json!("2xx")),
            ..Default::default()
        },
        ..Default::default()
    }
}

// "/animais" de "http://h:3333/animais?x=1"
fn caminho_da_url(url: &str) -> String {
    url::Url::parse(url)
        .map(|u| u.path().to_string())
        .unwrap_or_else(|_| url.to_string())
}
// #endregion

// #region Resposta real → teste
// O caso que a resposta de agora passaria: o status exato, o tempo com folga (3×, mínimo
// 500 ms) e o esquema inferido do JSON (tipos e campos obrigatórios, sem os valores)
pub fn de_resposta(pedido: Pedido, nome: &str, status: u16, tempo_ms: u128, corpo: &[u8]) -> Caso {
    let mut espera = Espera {
        status: Some(json!(status)),
        tempo_max_ms: Some(((tempo_ms as u64).saturating_mul(3)).max(500).div_ceil(100) * 100),
        ..Default::default()
    };
    if let Ok(v) = serde_json::from_slice::<Value>(corpo) {
        espera.esquema = Some(inferir_esquema(&v, 0));
    }
    Caso {
        nome: nome.into(),
        pedido,
        espera,
        ..Default::default()
    }
}

// Codifica para form-urlencoded, mas deixa {{variaveis}} como estão (a suíte troca depois)
fn form_com_variaveis(texto: &str) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(i) = resto.find("{{") {
        saida.extend(url::form_urlencoded::byte_serialize(resto[..i].as_bytes()));
        match resto[i..].find("}}") {
            Some(f) => {
                saida.push_str(&resto[i..i + f + 2]);
                resto = &resto[i + f + 2..];
            }
            None => {
                saida.extend(url::form_urlencoded::byte_serialize(resto[i..].as_bytes()));
                resto = "";
            }
        }
    }
    saida.extend(url::form_urlencoded::byte_serialize(resto.as_bytes()));
    saida
}

// O esquema de um valor: objeto com required, lista pelo primeiro item
pub fn inferir_esquema(v: &Value, nivel: usize) -> Value {
    if nivel > 8 {
        return json!({});
    }
    match v {
        Value::Object(m) => {
            let mut props = Map::new();
            for (k, x) in m {
                props.insert(k.clone(), inferir_esquema(x, nivel + 1));
            }
            json!({"type": "object", "required": m.keys().collect::<Vec<_>>(), "properties": props})
        }
        Value::Array(l) => match l.first() {
            Some(p) => json!({"type": "array", "items": inferir_esquema(p, nivel + 1)}),
            None => json!({"type": "array"}),
        },
        Value::String(_) => json!({"type": "string"}),
        Value::Bool(_) => json!({"type": "boolean"}),
        Value::Null => json!({"type": "null"}),
        Value::Number(n) => {
            if n.as_i64().is_some() || n.as_u64().is_some() {
                json!({"type": "integer"})
            } else {
                json!({"type": "number"})
            }
        }
    }
}
// #endregion

// #region YAML do caso
// O caso como item de lista ("- nome: …"), recuado para colar debaixo de casos:
// Uma suíte inteira com o caso (QA r5: só a lista de casos não colava numa suíte nova)
pub fn suite_com_caso(caso: &Caso) -> Result<String, String> {
    let nome = if caso.nome.trim().is_empty() {
        "Nova suíte".to_string()
    } else {
        caso.nome.clone()
    };
    let cabeca = yaml_limpo(&serde_json::json!({ "nome": nome }))?;
    Ok(format!("{cabeca}casos:\n{}", caso_em_yaml(caso)?))
}

pub fn caso_em_yaml(caso: &Caso) -> Result<String, String> {
    let texto = yaml_limpo(&vec![caso])?;
    Ok(texto.lines().map(|l| format!("  {l}\n")).collect())
}

// YAML de qualquer valor com números de verdade: o serde_json com arbitrary_precision vira
// `$serde_json::private::Number` se for direto para o serde_yaml
pub fn yaml_limpo<T: serde::Serialize>(valor: &T) -> Result<String, String> {
    let json = serde_json::to_value(valor).map_err(|e| format!("YAML: {e}"))?;
    serde_yaml::to_string(&para_yaml(&json)).map_err(|e| format!("YAML: {e}"))
}

// O valor do serde_json no do serde_yaml (inteiro fica inteiro; o resto, f64)
fn para_yaml(v: &Value) -> serde_yaml::Value {
    use serde_yaml::Value as Y;
    match v {
        Value::Null => Y::Null,
        Value::Bool(b) => Y::Bool(*b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Y::Number(i.into())
            } else if let Some(u) = n.as_u64() {
                Y::Number(u.into())
            } else {
                Y::Number(n.as_f64().unwrap_or(0.0).into())
            }
        }
        Value::String(s) => Y::String(s.clone()),
        Value::Array(l) => Y::Sequence(l.iter().map(para_yaml).collect()),
        Value::Object(m) => Y::Mapping(
            m.iter()
                .map(|(k, x)| (Y::String(k.clone()), para_yaml(x)))
                .collect(),
        ),
    }
}

// Troca valores secretos do pedido por variáveis ({{token}}, {{x_api_key}}…) e diz quais trocou
pub fn proteger_segredos(caso: &mut Caso) -> Vec<String> {
    proteger_segredos_em(caso, &mut BTreeMap::new())
}

// Como proteger_segredos, sabendo os nomes já usados (variável da suíte ou de outro caso: um
// valor diferente para "senha" vira senha_2, nunca o {{senha}} de outro valor)
pub fn proteger_segredos_em(
    caso: &mut Caso,
    ja_usados: &mut BTreeMap<String, String>,
) -> Vec<String> {
    use super::variaveis::nome_secreto;
    // Os {{nomes}} que o caso já usa ficam reservados (valor desconhecido: um literal novo
    // com o mesmo nome ganha _2, nunca reaproveita o {{senha}} de outro valor)
    if let Ok(texto) = serde_json::to_string(&caso.pedido) {
        let mut resto = texto.as_str();
        while let Some(i) = resto.find("{{") {
            let Some(f) = resto[i..].find("}}") else {
                break;
            };
            let nome = resto[i + 2..i + f].trim().to_ascii_lowercase();
            ja_usados
                .entry(nome)
                .or_insert_with(|| "\u{0}reservado".into());
            resto = &resto[i + f + 2..];
        }
    }
    // Nome da variável pelo nome do campo; o mesmo nome com valor diferente (senha da URL e
    // senha do corpo) ganha _2, _3… para o teste não mandar o mesmo valor nos dois lugares
    let usados: std::cell::RefCell<BTreeMap<String, String>> =
        std::cell::RefCell::new(std::mem::take(ja_usados));
    let variavel = |nome: &str, valor: &str| {
        let base: String = nome
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let mut u = usados.borrow_mut();
        let mut n = 1;
        loop {
            let candidato = if n == 1 {
                base.clone()
            } else {
                format!("{base}_{n}")
            };
            match u.get(&candidato) {
                Some(v) if v == valor => return format!("{{{{{candidato}}}}}"),
                Some(_) => n += 1,
                None => {
                    u.insert(candidato.clone(), valor.to_string());
                    return format!("{{{{{candidato}}}}}");
                }
            }
        }
    };
    let mut trocados = Vec::new();
    for (nome, valor) in caso.pedido.headers.iter_mut() {
        if valor.contains("{{") || valor.trim().is_empty() {
            continue;
        }
        let novo = if nome.eq_ignore_ascii_case("authorization") {
            match valor.split_once(' ') {
                Some((esquema, credencial)) if esquema.eq_ignore_ascii_case("bearer") => {
                    format!("Bearer {}", variavel("token", credencial))
                }
                Some((esquema, credencial)) if esquema.eq_ignore_ascii_case("basic") => {
                    format!("Basic {}", variavel("basic", credencial))
                }
                _ => variavel("token", valor),
            }
        } else if nome_secreto(nome) {
            variavel(nome, valor)
        } else {
            continue;
        };
        trocados.push(format!("{nome} → {}", so_variavel(&novo)));
        *valor = novo;
    }
    for (nome, valor) in caso.pedido.query.iter_mut() {
        if nome_secreto(nome) && !valor.contains("{{") && !valor.trim().is_empty() {
            *valor = variavel(nome, valor);
            trocados.push(format!("?{nome} → {valor}"));
        }
    }
    for c in caso.pedido.multipart.iter_mut() {
        if let Some(valor) = c.valor.as_mut()
            && nome_secreto(&c.nome)
            && !valor.contains("{{")
            && !valor.trim().is_empty()
        {
            *valor = variavel(&c.nome, valor);
            trocados.push(format!("corpo.{} → {valor}", c.nome));
        }
    }
    // A query escrita na própria URL (?api_key=…&access_token=…)
    if let Some((base, query)) = caso.pedido.url.clone().split_once('?') {
        let (query, fragmento) = match query.split_once('#') {
            Some((q, f)) => (q, format!("#{f}")),
            None => (query, String::new()),
        };
        let nova = trocar_pares(query, &variavel, "?", &mut trocados);
        caso.pedido.url = format!("{base}?{nova}{fragmento}");
    }
    // O corpo: JSON em qualquer nível, JSON dentro de texto ou form-urlencoded
    if let Some(corpo) = caso.pedido.corpo.as_mut() {
        match corpo {
            Value::String(texto) => {
                if let Ok(mut v) = serde_json::from_str::<Value>(texto)
                    && (v.is_object() || v.is_array())
                {
                    trocar_no_json(&mut v, "", &variavel, &mut trocados);
                    *texto = serde_json::to_string(&v).unwrap_or_default();
                } else if texto.contains('=') && !texto.contains(char::is_whitespace) {
                    *texto = trocar_pares(texto, &variavel, "corpo.", &mut trocados);
                }
            }
            outro => trocar_no_json(outro, "", &variavel, &mut trocados),
        }
    }
    *ja_usados = usados.into_inner();
    trocados
}

// O {{nome}} de dentro do valor ("Bearer {{token}}" → "{{token}}")
fn so_variavel(valor: &str) -> &str {
    match (valor.find("{{"), valor.rfind("}}")) {
        (Some(i), Some(f)) if f > i => &valor[i..f + 2],
        _ => valor,
    }
}

// Pares chave=valor (query ou form): os de nome secreto viram {{variavel}}
fn trocar_pares(
    texto: &str,
    variavel: &dyn Fn(&str, &str) -> String,
    prefixo: &str,
    trocados: &mut Vec<String>,
) -> String {
    texto
        .split('&')
        .map(|par| match par.split_once('=') {
            Some((k, v))
                if super::variaveis::nome_secreto(k) && !v.is_empty() && !v.contains("{{") =>
            {
                let nova = variavel(k, v);
                trocados.push(format!("{prefixo}{k} → {nova}"));
                format!("{k}={nova}")
            }
            _ => par.to_string(),
        })
        .collect::<Vec<_>>()
        .join("&")
}

// Os valores de chaves secretas no JSON (qualquer nível) viram {{variavel}}
fn trocar_no_json(
    v: &mut Value,
    caminho: &str,
    variavel: &dyn Fn(&str, &str) -> String,
    trocados: &mut Vec<String>,
) {
    match v {
        Value::Object(m) => {
            for (k, x) in m.iter_mut() {
                let aqui = if caminho.is_empty() {
                    k.clone()
                } else {
                    format!("{caminho}.{k}")
                };
                let literal = matches!(x, Value::String(t) if !t.is_empty() && !t.contains("{{"))
                    || x.is_number();
                if super::variaveis::nome_secreto(k) && literal {
                    let original = match &*x {
                        Value::String(t) => t.clone(),
                        outro => outro.to_string(),
                    };
                    let nova = variavel(k, &original);
                    trocados.push(format!("corpo.{aqui} → {nova}"));
                    *x = Value::String(nova);
                } else {
                    trocar_no_json(x, &aqui, variavel, trocados);
                }
            }
        }
        Value::Array(l) => {
            for (i, x) in l.iter_mut().enumerate() {
                trocar_no_json(x, &format!("{caminho}[{i}]"), variavel, trocados);
            }
        }
        _ => {}
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // O que a importação deixa de fora é dito: corpo binário do curl e arquivo do Postman
    #[test]
    fn importar_avisa_o_que_ficou_de_fora() {
        let (s, avisos) = importar("curl -X POST http://h/x --data-binary @/tmp/a.bin").unwrap();
        assert!(s.casos[0].pedido.corpo.is_none());
        assert!(avisos.iter().any(|a| a.contains("não foi levado")), "{avisos:?}");
        let postman = r#"{"info":{"name":"C","schema":"https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
            "item":[{"name":"Envia","request":{"method":"POST","url":"http://h/u","body":{"mode":"formdata",
            "formdata":[{"key":"foto","type":"file","src":"/home/ana/foto.png"}]}}}]}"#;
        let (_, avisos) = importar(postman).unwrap();
        assert!(avisos.iter().any(|a| a.contains("Arquivos do disco")), "{avisos:?}");
    }

    // OpenAPI 3: base, parâmetro de caminho, status 201, $ref resolvido, exemplo de corpo
    #[test]
    fn openapi_vira_suite() {
        let s = de_openapi(
            r##"
openapi: 3.0.0
info: { title: Manejo }
servers: [ { url: "http://localhost:3333/" } ]
security: [ { bearer: [] } ]
paths:
  /animais/{id}:
    get:
      summary: Detalhe do animal
      responses:
        "200": { content: { application/json: { schema: { $ref: "#/components/schemas/Animal" } } } }
  /animais:
    post:
      operationId: criarAnimal
      requestBody: { content: { application/json: { schema: { $ref: "#/components/schemas/Animal" } } } }
      responses: { "201": { description: ok } }
components:
  schemas:
    Animal: { type: object, required: [brinco], properties: { brinco: { type: string }, peso: { type: number } } }
"##,
        )
        .unwrap();
        assert_eq!(s.nome, "Manejo");
        assert_eq!(s.variaveis["base"], "http://localhost:3333");
        let get = &s.casos[0];
        assert_eq!(get.pedido.url, "{{base}}/animais/{{id}}");
        assert_eq!(
            get.espera.esquema.as_ref().unwrap()["required"],
            json!(["brinco"])
        );
        assert_eq!(get.pedido.headers["Authorization"], "Bearer {{token}}");
        let post = &s.casos[1];
        assert_eq!(post.nome, "criarAnimal");
        assert_eq!(post.espera.status, Some(json!(201)));
        assert_eq!(
            post.pedido.corpo,
            Some(json!({"brinco": "texto", "peso": 1}))
        );
        assert!(super::super::suite::validar(&s).is_ok());
    }

    // curl e resposta real viram casos válidos; o esquema inferido aceita a própria resposta
    #[test]
    fn curl_e_resposta() {
        let c = de_curl("curl -X POST http://h:3333/sessoes -H 'Content-Type: application/json' -d '{\"email\":\"a@b\"}'").unwrap();
        assert_eq!(c.nome, "POST /sessoes");
        assert_eq!(c.pedido.corpo, Some(json!({"email": "a@b"})));
        let corpo = br#"{"dados":[{"id":1,"brinco":"BR-1","peso":320.5}],"total":1}"#;
        let t = de_resposta(c.pedido.clone(), "Lista", 200, 40, corpo);
        assert_eq!(t.espera.tempo_max_ms, Some(500));
        let e = t.espera.esquema.unwrap();
        assert!(
            super::super::esquema::validar(&e, &serde_json::from_slice(corpo).unwrap()).is_empty()
        );
        assert!(!super::super::esquema::validar(&e, &json!({"dados": "x", "total": 1})).is_empty());
        // O YAML colado debaixo de casos: lê de volta como suíte válida
        let t = de_resposta(c.pedido.clone(), "Lista", 200, 40, corpo);
        let yaml = format!("casos:\n{}", caso_em_yaml(&t).unwrap());
        let s = super::super::suite::ler_texto(&yaml, "colado").unwrap();
        assert_eq!(s.casos[0].espera.status, Some(json!(200)));
    }

    // QA r1: "Virar teste" gera status: 200 (não a struct do serde) e não leva segredo literal
    #[test]
    fn virar_teste_sem_struct_e_sem_segredo() {
        let mut pedido = Pedido {
            url: "http://x/a".into(),
            ..Default::default()
        };
        pedido
            .headers
            .insert("Authorization".into(), "Bearer tok-SEGREDO-abc123".into());
        pedido.headers.insert("X-API-Key".into(), "k-999".into());
        pedido
            .headers
            .insert("Accept".into(), "application/json".into());
        pedido.query.insert("access_token".into(), "q-555".into());
        let mut caso = de_resposta(pedido, "A", 200, 40, br#"{"id": 1, "preco": 9.5}"#);
        let trocados = proteger_segredos(&mut caso);
        assert_eq!(trocados.len(), 3, "{trocados:?}");
        let yaml = caso_em_yaml(&caso).unwrap();
        assert!(yaml.contains("status: 200"), "{yaml}");
        assert!(!yaml.contains("serde_json"), "{yaml}");
        for segredo in ["tok-SEGREDO-abc123", "k-999", "q-555"] {
            assert!(!yaml.contains(segredo), "{segredo}: {yaml}");
        }
        assert!(
            yaml.contains("Bearer {{token}}") && yaml.contains("{{x_api_key}}"),
            "{yaml}"
        );
        assert!(yaml.contains("application/json"), "{yaml}");
        // QA r2 (A1): query na própria URL e o corpo (JSON em qualquer nível e form)
        let mut caso = de_resposta(
            Pedido {
                metodo: "POST".into(),
                url: "http://h/v?api_key=QAKEY-111&access_token=QATOK-222&pagina=2".into(),
                corpo: Some(
                    json!({"usuario": "ana", "senha": "QASENHA-666", "password": "QAPW-777",
                    "conta": {"client_secret": "QACS-888", "itens": [{"token": "QATK-999"}]}}),
                ),
                ..Default::default()
            },
            "B",
            200,
            10,
            b"{}",
        );
        let trocados = proteger_segredos(&mut caso);
        let yaml2 = caso_em_yaml(&caso).unwrap();
        for segredo in [
            "QAKEY-111",
            "QATOK-222",
            "QASENHA-666",
            "QAPW-777",
            "QACS-888",
            "QATK-999",
        ] {
            assert!(!yaml2.contains(segredo), "{segredo}: {yaml2}");
        }
        assert!(
            yaml2.contains("pagina=2") && yaml2.contains("usuario: ana"),
            "{yaml2}"
        );
        assert_eq!(trocados.len(), 6, "{trocados:?}");
        let mut form = de_resposta(
            Pedido {
                url: "http://h/t".into(),
                corpo: Some(json!(
                    "grant_type=password&client_secret=CS-1&password=PW-2"
                )),
                ..Default::default()
            },
            "C",
            200,
            10,
            b"{}",
        );
        proteger_segredos(&mut form);
        let yaml3 = caso_em_yaml(&form).unwrap();
        assert!(
            !yaml3.contains("CS-1") && !yaml3.contains("PW-2"),
            "{yaml3}"
        );
        assert!(yaml3.contains("grant_type=password"), "{yaml3}");
        // QA r3 (M4): mesmo nome com valores diferentes vira variáveis diferentes
        let mut dois = de_resposta(
            Pedido {
                metodo: "POST".into(),
                url: "http://h/v?senha=QAS-3&client_secret=CQ-1".into(),
                corpo: Some(
                    json!({"conta": {"senha": "QASENHA-666"}, "client_secret": "CB-2", "senha": "QAS-3"}),
                ),
                ..Default::default()
            },
            "D",
            200,
            10,
            b"{}",
        );
        proteger_segredos(&mut dois);
        let y = caso_em_yaml(&dois).unwrap();
        assert!(
            y.contains("senha={{senha}}") && y.contains("client_secret={{client_secret}}"),
            "{y}"
        );
        assert!(
            y.contains("{{senha_2}}") && y.contains("{{client_secret_2}}"),
            "{y}"
        );
        assert_eq!(
            y.matches("{{senha}}").count(),
            2,
            "o mesmo valor reusa a variável: {y}"
        );
        // E o YAML volta a ser uma suíte válida
        let suite = format!("casos:\n{yaml}");
        super::super::suite::ler_texto(&suite, "v.yaml").unwrap();
    }

    // QA r3 (A2): o corpo form-urlencoded que a tela envia vai para o caso (não o JSON antigo)
    #[test]
    fn virar_teste_usa_o_form_enviado() {
        let r: Requisicao = serde_json::from_value(json!({
            "id": "1", "name": "Form", "method": "POST", "url": "http://h/v",
            "body": "{\"velho\": \"json\"}", "bodyType": "urlencoded",
            "formData": [
                {"id": "a", "key": "usuario", "value": "ana maria", "type": "text", "enabled": true},
                {"id": "b", "key": "senha", "value": "QAFS-1", "type": "text", "enabled": true},
                {"id": "c", "key": "SECRET_KEY", "value": "QAFSK-4", "type": "text", "enabled": true},
                {"id": "d", "key": "desligado", "value": "x", "type": "text", "enabled": false},
                {"id": "e", "key": "base", "value": "{{base}}/a", "type": "text", "enabled": true}
            ]
        }))
        .unwrap();
        let mut caso = de_requisicao(&r);
        assert_eq!(
            caso.pedido.corpo,
            Some(json!(
                "usuario=ana+maria&senha=QAFS-1&SECRET_KEY=QAFSK-4&base={{base}}%2Fa"
            ))
        );
        assert_eq!(
            caso.pedido.headers["Content-Type"],
            "application/x-www-form-urlencoded"
        );
        proteger_segredos(&mut caso);
        let y = caso_em_yaml(&caso).unwrap();
        assert!(
            !y.contains("QAFS-1") && !y.contains("QAFSK-4") && !y.contains("velho"),
            "{y}"
        );
        assert!(y.contains("usuario=ana+maria"), "{y}");
    }

    // QA r4 (A1): multipart vira multipart (texto e arquivo), com os segredos nomeados no aviso
    #[test]
    fn virar_teste_multipart_com_arquivo() {
        let r: Requisicao = serde_json::from_value(json!({
            "id": "1", "name": "MP", "method": "POST", "url": "http://h/v", "bodyType": "form-data",
            "headers": [{"id": "h", "key": "Content-Type", "value": "multipart/form-data; boundary=velha", "enabled": true}],
            "formData": [
                {"id": "a", "key": "usuario", "value": "ana", "type": "text", "enabled": true},
                {"id": "b", "key": "senha", "value": "QAMP-9", "type": "text", "enabled": true},
                {"id": "c", "key": "arquivo", "value": "", "type": "file", "enabled": true,
                 "fileInfo": {"name": "arq.txt", "path": "/tmp/arq.txt", "size": 3}}
            ]
        }))
        .unwrap();
        let mut caso = de_requisicao(&r);
        assert!(caso.pedido.corpo.is_none());
        assert!(
            !caso
                .pedido
                .headers
                .keys()
                .any(|k| k.eq_ignore_ascii_case("content-type")),
            "a fronteira velha não fica"
        );
        assert_eq!(caso.pedido.multipart.len(), 3);
        assert_eq!(
            caso.pedido.multipart[2].arquivo.as_deref(),
            Some("/tmp/arq.txt")
        );
        let trocados = proteger_segredos(&mut caso);
        assert_eq!(trocados, ["corpo.senha → {{senha}}"]);
        let y = caso_em_yaml(&caso).unwrap();
        assert!(
            !y.contains("QAMP-9") && y.contains("arquivo: /tmp/arq.txt"),
            "{y}"
        );
        // O aviso diz o nome de cada um (não um {{token}} fixo)
        let mut c2 = caso.clone();
        c2.pedido
            .headers
            .insert("Authorization".into(), "Bearer T-1".into());
        c2.pedido.query.insert("senha".into(), "OUTRA".into());
        let t = proteger_segredos(&mut c2);
        assert!(
            t.contains(&"Authorization → {{token}}".to_string()),
            "{t:?}"
        );
        assert!(
            t.contains(&"?senha → {{senha_2}}".to_string()),
            "o {{senha}} do multipart é outro valor: {t:?}"
        );
    }
}
// #endregion
