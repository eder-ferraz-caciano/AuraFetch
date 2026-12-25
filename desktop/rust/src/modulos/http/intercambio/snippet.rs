#[allow(unused_imports)]
use super::*;

// #region Requisição → snippet
// O comando curl da requisição montada (variáveis já trocadas)
pub fn para_curl(p: &Pedido) -> String {
    let mut s = format!("curl --location --request {} {}", p.metodo, aspas(&p.url));
    for (k, v) in &p.headers {
        s.push_str(&format!(" \\\n  --header {}", aspas(&format!("{k}: {v}"))));
    }
    if !p.corpo.is_empty() {
        match std::str::from_utf8(&p.corpo) {
            Ok(texto) => s.push_str(&format!(" \\\n  --data-raw {}", aspas(texto))),
            Err(_) => s.push_str(" \\\n  --data-binary @arquivo"),
        }
    }
    s
}

// O fetch do JavaScript
pub fn para_fetch(p: &Pedido) -> String {
    let mut headers = Map::new();
    for (k, v) in &p.headers {
        headers.insert(k.clone(), Value::String(v.clone()));
    }
    let mut s = format!(
        "const resposta = await fetch({}, {{\n  method: {},\n  headers: {}",
        Value::String(p.url.clone()),
        Value::String(p.metodo.clone()),
        recuar(
            &serde_json::to_string_pretty(&headers).unwrap_or_default(),
            "  "
        )
    );
    if !p.corpo.is_empty() {
        match std::str::from_utf8(&p.corpo) {
            Ok(texto) => s.push_str(&format!(",\n  body: {}", Value::String(texto.to_string()))),
            Err(_) => s.push_str(",\n  body: arquivo // corpo binário: use um Blob/File"),
        }
    }
    s.push_str("\n});\nconsole.log(resposta.status, await resposta.text());");
    s
}

// O requests do Python
pub fn para_python(p: &Pedido) -> String {
    let mut s = String::from("import requests\n\n");
    s.push_str(&format!("url = {}\n", py(&p.url)));
    s.push_str("headers = {\n");
    for (k, v) in &p.headers {
        s.push_str(&format!("    {}: {},\n", py(k), py(v)));
    }
    s.push_str("}\n");
    let corpo = if p.corpo.is_empty() {
        String::new()
    } else {
        match std::str::from_utf8(&p.corpo) {
            Ok(texto) => {
                s.push_str(&format!("dados = {}\n", py(texto)));
                ", data=dados.encode()".into()
            }
            Err(_) => {
                s.push_str("dados = open(\"arquivo\", \"rb\").read()  # corpo binário\n");
                ", data=dados".into()
            }
        }
    };
    s.push_str(&format!(
        "\nresposta = requests.request({}, url, headers=headers{corpo}, timeout=30)\nprint(resposta.status_code, resposta.text)",
        py(&p.metodo)
    ));
    s
}

// Aspas simples do shell ('it'\''s')
pub(super) fn aspas(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "'\\''"))
}

// Uma string do Python (o JSON serve: aspas duplas e os mesmos escapes)
pub(super) fn py(texto: &str) -> String {
    Value::String(texto.to_string()).to_string()
}

// Recua as linhas depois da primeira
pub(super) fn recuar(texto: &str, recuo: &str) -> String {
    texto.replace('\n', &format!("\n{recuo}"))
}
// #endregion
