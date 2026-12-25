//! Criar casos depressa: de um OpenAPI/Swagger (um caso por operação, com o status e o
//! esquema da resposta), de uma coleção Postman/Insomnia, de um curl, ou de uma resposta
//! real ("transformar em teste": o status, o tempo e o esquema inferido do JSON).

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::suite::{Caso, Espera, Pedido, Suite};
use crate::modulos::http::modelo::{No, Requisicao};

// #region OpenAPI / Swagger
// Uma suíte com um caso por operação (GET primeiro); a base vira a variável {{base}}
pub fn de_openapi(texto: &str) -> Result<Suite, String> {
    let doc: Value = serde_yaml::from_str(texto.strip_prefix('\u{feff}').unwrap_or(texto))
        .map_err(|e| format!("OpenAPI: não li o arquivo ({e})"))?;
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
            casos.push(caso_da_operacao(&doc, rota, metodo, op, versao));
        }
    }
    casos.sort_by_key(|c: &Caso| (c.pedido.metodo != "GET", c.pedido.url.clone()));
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
    let importado = crate::modulos::http::intercambio::importar(texto)?;
    let mut suite = Suite::default();
    for w in &importado.workspaces {
        if suite.nome.is_empty() {
            suite.nome = w.name.clone();
        }
        juntar_requisicoes(w, "", &mut suite.casos);
    }
    for g in &importado.globais {
        suite.variaveis.insert(g.key.clone(), g.value.clone());
    }
    if suite.casos.is_empty() {
        return Err("A coleção não tem requisições HTTP.".into());
    }
    Ok(suite)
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
    let corpo = if r.body.trim().is_empty() || r.body_type == "none" {
        None
    } else if r.body_type == "json" {
        Some(serde_json::from_str(&r.body).unwrap_or_else(|_| Value::String(r.body.clone())))
    } else {
        Some(Value::String(r.body.clone()))
    };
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
    use super::variaveis::nome_secreto;
    let variavel = |nome: &str| {
        let v: String = nome
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        format!("{{{{{v}}}}}")
    };
    let mut trocados = Vec::new();
    for (nome, valor) in caso.pedido.headers.iter_mut() {
        if valor.contains("{{") || valor.trim().is_empty() {
            continue;
        }
        let novo = if nome.eq_ignore_ascii_case("authorization") {
            match valor.split_once(' ') {
                Some((esquema, _)) if esquema.eq_ignore_ascii_case("bearer") => {
                    "Bearer {{token}}".to_string()
                }
                Some((esquema, _)) if esquema.eq_ignore_ascii_case("basic") => {
                    "Basic {{basic}}".to_string()
                }
                _ => "{{token}}".to_string(),
            }
        } else if nome_secreto(nome) {
            variavel(nome)
        } else {
            continue;
        };
        *valor = novo;
        trocados.push(nome.clone());
    }
    for (nome, valor) in caso.pedido.query.iter_mut() {
        if nome_secreto(nome) && !valor.contains("{{") && !valor.trim().is_empty() {
            *valor = variavel(nome);
            trocados.push(format!("?{nome}"));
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
    trocados
}

// Pares chave=valor (query ou form): os de nome secreto viram {{variavel}}
fn trocar_pares(
    texto: &str,
    variavel: &dyn Fn(&str) -> String,
    prefixo: &str,
    trocados: &mut Vec<String>,
) -> String {
    texto
        .split('&')
        .map(|par| match par.split_once('=') {
            Some((k, v))
                if super::variaveis::nome_secreto(k) && !v.is_empty() && !v.contains("{{") =>
            {
                trocados.push(format!("{prefixo}{k}"));
                format!("{k}={}", variavel(k))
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
    variavel: &dyn Fn(&str) -> String,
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
                    *x = Value::String(variavel(k));
                    trocados.push(format!("corpo.{aqui}"));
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
        // E o YAML volta a ser uma suíte válida
        let suite = format!("casos:\n{yaml}");
        super::super::suite::ler_texto(&suite, "v.yaml").unwrap();
    }
}
// #endregion
