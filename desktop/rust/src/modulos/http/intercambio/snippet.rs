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

// O axios do Node/JavaScript
pub fn para_axios(p: &Pedido) -> String {
    let mut headers = Map::new();
    for (k, v) in &p.headers {
        headers.insert(k.clone(), Value::String(v.clone()));
    }
    let mut s = format!(
        "import axios from \"axios\";\n\nconst resposta = await axios.request({{\n  method: {},\n  url: {},\n  headers: {},\n  validateStatus: () => true",
        Value::String(p.metodo.clone()),
        Value::String(p.url.clone()),
        recuar(
            &serde_json::to_string_pretty(&headers).unwrap_or_default(),
            "  "
        )
    );
    if !p.corpo.is_empty() {
        match std::str::from_utf8(&p.corpo) {
            Ok(texto) => s.push_str(&format!(",\n  data: {}", Value::String(texto.to_string()))),
            Err(_) => s.push_str(",\n  data: undefined // corpo binário: use fs.readFileSync no arquivo"),
        }
    }
    s.push_str("\n});\nconsole.log(resposta.status, resposta.data);");
    s
}

// O net/http do Go
pub fn para_go(p: &Pedido) -> String {
    let corpo = if p.corpo.is_empty() {
        "nil".to_string()
    } else {
        match std::str::from_utf8(&p.corpo) {
            Ok(texto) => format!("strings.NewReader({})", py(texto)),
            Err(_) => "nil /* corpo binário: abra o arquivo com os.Open */".to_string(),
        }
    };
    let mut s = format!(
        "package main\n\nimport (\n\t\"fmt\"\n\t\"io\"\n\t\"net/http\"\n\t\"strings\"\n)\n\nfunc main() {{\n\treq, err := http.NewRequest({}, {}, {corpo})\n\tif err != nil {{\n\t\tpanic(err)\n\t}}\n",
        py(&p.metodo),
        py(&p.url)
    );
    for (k, v) in &p.headers {
        s.push_str(&format!("\treq.Header.Set({}, {})\n", py(k), py(v)));
    }
    s.push_str("\tresp, err := http.DefaultClient.Do(req)\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tdefer resp.Body.Close()\n\tcorpo, _ := io.ReadAll(resp.Body)\n\tfmt.Println(resp.StatusCode, string(corpo))\n}\n\n// strings fica sem uso quando não há corpo\nvar _ = strings.NewReader");
    s
}

// O reqwest (bloqueante) do Rust
pub fn para_reqwest(p: &Pedido) -> String {
    let metodo = match p.metodo.as_str() {
        m @ ("GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS") => {
            format!("reqwest::Method::{m}")
        }
        outro => format!("reqwest::Method::from_bytes(b{})?", py(outro)),
    };
    let mut s = format!(
        "// Cargo.toml: reqwest = {{ version = \"0.12\", features = [\"blocking\"] }}\nfn main() -> Result<(), Box<dyn std::error::Error>> {{\n    let resposta = reqwest::blocking::Client::new()\n        .request({metodo}, {})\n",
        py(&p.url)
    );
    for (k, v) in &p.headers {
        s.push_str(&format!("        .header({}, {})\n", py(k), py(v)));
    }
    if !p.corpo.is_empty() {
        match std::str::from_utf8(&p.corpo) {
            Ok(texto) => s.push_str(&format!("        .body({})\n", py(texto))),
            Err(_) => s.push_str("        .body(std::fs::read(\"arquivo\")?) // corpo binário\n"),
        }
    }
    s.push_str("        .send()?;\n    println!(\"{} {}\", resposta.status(), resposta.text()?);\n    Ok(())\n}");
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
