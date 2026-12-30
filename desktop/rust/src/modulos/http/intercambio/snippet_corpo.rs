//! Snippets com arquivo: corpo binário e form-data em cada linguagem, com os caminhos de verdade
//! (o pedido montado só tem os bytes, e um multipart cru não serve de exemplo).

#[allow(unused_imports)]
use super::*;

use super::snippet::{aspas, py, recuar};

// #region Tipos
/// De onde vem o corpo, para o snippet.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Fonte {
    /// Os bytes do pedido (JSON, texto, urlencoded...).
    #[default]
    Bytes,
    /// Um arquivo inteiro (corpo binário).
    Arquivo(String),
    /// Os campos do form-data, na ordem.
    Multipart(Vec<(String, Campo)>),
}

/// Um campo do form-data.
#[derive(Debug, Clone, PartialEq)]
pub enum Campo {
    Texto(String),
    /// Caminho e nome do arquivo.
    Arquivo(String, String),
}
// #endregion

// #region Fonte
// A fonte do corpo da requisição, com as variáveis trocadas nos campos de texto
pub fn fonte(r: &Requisicao, escopo: &montagem::Escopo) -> Fonte {
    let v = |t: &str| escopo.aplicar(t);
    match r.body_type.as_str() {
        "binary" => match &r.binary_file {
            Some(a) if !a.path.is_empty() => Fonte::Arquivo(a.path.clone()),
            _ => Fonte::Bytes,
        },
        "form-data" => Fonte::Multipart(
            r.form_data
                .iter()
                .filter(|f| f.enabled && !f.key.is_empty())
                .map(|f| {
                    let campo = match f.file_info.as_ref().filter(|_| f.tipo == "file") {
                        Some(i) => Campo::Arquivo(i.path.clone(), i.name.clone()),
                        None => Campo::Texto(v(&f.value)),
                    };
                    (v(&f.key), campo)
                })
                .collect(),
        ),
        _ => Fonte::Bytes,
    }
}

// O snippet da linguagem (0 cURL, 1 fetch, 2 Python, 3 axios, 4 Go, 5 reqwest) e a sintaxe
pub fn codigo(lingua: i64, p: &Pedido, fonte: &Fonte) -> (String, &'static str) {
    let sintaxe = match lingua {
        1 | 3 => "javascript",
        2 => "python",
        4 => "go",
        5 => "rust",
        _ => "shell",
    };
    let texto = match (fonte, lingua) {
        (Fonte::Bytes, 1) => para_fetch(p),
        (Fonte::Bytes, 2) => para_python(p),
        (Fonte::Bytes, 3) => para_axios(p),
        (Fonte::Bytes, 4) => para_go(p),
        (Fonte::Bytes, 5) => para_reqwest(p),
        (Fonte::Bytes, _) => para_curl(p),
        (f, 1) => fetch_com(p, f),
        (f, 2) => python_com(p, f),
        (f, 3) => axios_com(p, f),
        (f, 4) => go_com(p, f),
        (f, 5) => reqwest_com(p, f),
        (f, _) => curl_com(p, f),
    };
    (texto, sintaxe)
}

// Os headers do snippet: no form-data, sem o Content-Type (a biblioteca põe a fronteira)
fn headers(p: &Pedido, fonte: &Fonte) -> Vec<(String, String)> {
    p.headers
        .iter()
        .filter(|(k, _)| {
            !(matches!(fonte, Fonte::Multipart(_)) && k.eq_ignore_ascii_case("content-type"))
        })
        .cloned()
        .collect()
}
// #endregion

// #region Linguagens
// curl: -F/--form-string no form-data, --data-binary @arquivo no binário
fn curl_com(p: &Pedido, fonte: &Fonte) -> String {
    let mut s = format!("curl --location --request {} {}", p.metodo, aspas(&p.url));
    for (k, v) in headers(p, fonte) {
        s.push_str(&format!(" \\\n  --header {}", aspas(&format!("{k}: {v}"))));
    }
    match fonte {
        Fonte::Arquivo(caminho) => {
            s.push_str(&format!(" \\\n  --data-binary {}", aspas(&format!("@{caminho}"))))
        }
        Fonte::Multipart(campos) => {
            for (nome, campo) in campos {
                match campo {
                    Campo::Texto(t) => s.push_str(&format!(
                        " \\\n  --form-string {}",
                        aspas(&format!("{nome}={t}"))
                    )),
                    Campo::Arquivo(caminho, _) => s.push_str(&format!(
                        " \\\n  --form {}",
                        aspas(&format!("{nome}=@\"{}\"", caminho.replace('"', "\\\"")))
                    )),
                }
            }
        }
        Fonte::Bytes => {}
    }
    s
}

// fetch do Node 20+: openAsBlob lê o arquivo, FormData monta o multipart
fn fetch_com(p: &Pedido, fonte: &Fonte) -> String {
    let mut h = Map::new();
    for (k, v) in headers(p, fonte) {
        h.insert(k, Value::String(v));
    }
    let mut s = String::from("import { openAsBlob } from \"node:fs\";\n\n");
    let corpo = match fonte {
        Fonte::Arquivo(caminho) => format!("await openAsBlob({})", py(caminho)),
        Fonte::Multipart(campos) => {
            s.push_str("const form = new FormData();\n");
            for (nome, campo) in campos {
                match campo {
                    Campo::Texto(t) => {
                        s.push_str(&format!("form.append({}, {});\n", py(nome), py(t)))
                    }
                    Campo::Arquivo(caminho, arquivo) => s.push_str(&format!(
                        "form.append({}, await openAsBlob({}), {});\n",
                        py(nome),
                        py(caminho),
                        py(arquivo)
                    )),
                }
            }
            s.push('\n');
            "form".into()
        }
        Fonte::Bytes => "undefined".into(),
    };
    s.push_str(&format!(
        "const resposta = await fetch({}, {{\n  method: {},\n  headers: {},\n  body: {corpo}\n}});\nconsole.log(resposta.status, await resposta.text());",
        py(&p.url),
        py(&p.metodo),
        recuar(&serde_json::to_string_pretty(&h).unwrap_or_default(), "  ")
    ));
    s
}

// requests: files= e data= no form-data, o arquivo aberto no binário
fn python_com(p: &Pedido, fonte: &Fonte) -> String {
    let mut s = String::from("import requests\n\n");
    s.push_str(&format!("url = {}\nheaders = {{\n", py(&p.url)));
    for (k, v) in headers(p, fonte) {
        s.push_str(&format!("    {}: {},\n", py(&k), py(&v)));
    }
    s.push_str("}\n");
    let extra = match fonte {
        Fonte::Arquivo(caminho) => {
            s.push_str(&format!("dados = open({}, \"rb\")\n", py(caminho)));
            ", data=dados"
        }
        Fonte::Multipart(campos) => {
            s.push_str("dados = [\n");
            for (nome, campo) in campos {
                if let Campo::Texto(t) = campo {
                    s.push_str(&format!("    ({}, {}),\n", py(nome), py(t)));
                }
            }
            s.push_str("]\narquivos = [\n");
            for (nome, campo) in campos {
                if let Campo::Arquivo(caminho, arquivo) = campo {
                    s.push_str(&format!(
                        "    ({}, ({}, open({}, \"rb\"))),\n",
                        py(nome),
                        py(arquivo),
                        py(caminho)
                    ));
                }
            }
            s.push_str("]\n");
            ", data=dados, files=arquivos"
        }
        Fonte::Bytes => "",
    };
    s.push_str(&format!(
        "\nresposta = requests.request({}, url, headers=headers{extra}, timeout=30)\nprint(resposta.status_code, resposta.text)",
        py(&p.metodo)
    ));
    s
}

// axios no Node: fs para o arquivo, o pacote form-data para o multipart
fn axios_com(p: &Pedido, fonte: &Fonte) -> String {
    let mut h = Map::new();
    for (k, v) in headers(p, fonte) {
        h.insert(k, Value::String(v));
    }
    let mut s = String::from("import axios from \"axios\";\nimport fs from \"node:fs\";\n");
    let (dados, mais_headers) = match fonte {
        Fonte::Arquivo(caminho) => (format!("fs.readFileSync({})", py(caminho)), ""),
        Fonte::Multipart(campos) => {
            s.push_str("import FormData from \"form-data\";\n\nconst form = new FormData();\n");
            for (nome, campo) in campos {
                match campo {
                    Campo::Texto(t) => {
                        s.push_str(&format!("form.append({}, {});\n", py(nome), py(t)))
                    }
                    Campo::Arquivo(caminho, arquivo) => s.push_str(&format!(
                        "form.append({}, fs.createReadStream({}), {});\n",
                        py(nome),
                        py(caminho),
                        py(arquivo)
                    )),
                }
            }
            ("form".into(), ", ...form.getHeaders()")
        }
        Fonte::Bytes => ("undefined".into(), ""),
    };
    let base = recuar(&serde_json::to_string_pretty(&h).unwrap_or_default(), "  ");
    let headers_js = if mais_headers.is_empty() {
        base
    } else {
        format!("{{ ...{base}{mais_headers} }}")
    };
    s.push_str(&format!(
        "\nconst resposta = await axios.request({{\n  method: {},\n  url: {},\n  headers: {headers_js},\n  data: {dados},\n  validateStatus: () => true\n}});\nconsole.log(resposta.status, resposta.data);",
        py(&p.metodo),
        py(&p.url)
    ));
    s
}

// Go: os.Open no binário, mime/multipart no form-data
fn go_com(p: &Pedido, fonte: &Fonte) -> String {
    // Só os imports usados (Go recusa import sobrando)
    let (bytes, multipart, os) = match fonte {
        Fonte::Arquivo(_) => (false, false, true),
        Fonte::Multipart(_) => (true, true, true),
        Fonte::Bytes => (true, false, false),
    };
    let mut imports = Vec::new();
    if bytes {
        imports.push("bytes");
    }
    imports.extend(["fmt", "io"]);
    if multipart {
        imports.push("mime/multipart");
    }
    imports.push("net/http");
    if os {
        imports.push("os");
    }
    let mut s = String::from("package main\n\nimport (\n");
    for i in imports {
        s.push_str(&format!("\t\"{i}\"\n"));
    }
    s.push_str(")\n\nfunc main() {\n");
    match fonte {
        Fonte::Arquivo(caminho) => s.push_str(&format!(
            "\tcorpo, err := os.Open({})\n\tif err != nil {{\n\t\tpanic(err)\n\t}}\n\tdefer corpo.Close()\n",
            py(caminho)
        )),
        Fonte::Multipart(campos) => {
            s.push_str("\tcorpo := &bytes.Buffer{}\n\tform := multipart.NewWriter(corpo)\n");
            for (nome, campo) in campos {
                match campo {
                    Campo::Texto(t) => {
                        s.push_str(&format!("\tform.WriteField({}, {})\n", py(nome), py(t)))
                    }
                    Campo::Arquivo(caminho, arquivo) => s.push_str(&format!(
                        "\tif f, err := os.Open({}); err == nil {{\n\t\tparte, _ := form.CreateFormFile({}, {})\n\t\tio.Copy(parte, f)\n\t\tf.Close()\n\t}} else {{\n\t\tpanic(err)\n\t}}\n",
                        py(caminho),
                        py(nome),
                        py(arquivo)
                    )),
                }
            }
            s.push_str("\tform.Close()\n");
        }
        Fonte::Bytes => s.push_str("\tcorpo := &bytes.Buffer{}\n"),
    }
    s.push_str(&format!(
        "\treq, err := http.NewRequest({}, {}, corpo)\n\tif err != nil {{\n\t\tpanic(err)\n\t}}\n",
        py(&p.metodo),
        py(&p.url)
    ));
    for (k, v) in headers(p, fonte) {
        s.push_str(&format!("\treq.Header.Set({}, {})\n", py(&k), py(&v)));
    }
    if matches!(fonte, Fonte::Multipart(_)) {
        s.push_str("\treq.Header.Set(\"Content-Type\", form.FormDataContentType())\n");
    }
    s.push_str("\tresp, err := http.DefaultClient.Do(req)\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tdefer resp.Body.Close()\n\tresposta, _ := io.ReadAll(resp.Body)\n\tfmt.Println(resp.StatusCode, string(resposta))\n}\n");
    s
}

// reqwest (bloqueante, feature multipart): Form no form-data, fs::read no binário
fn reqwest_com(p: &Pedido, fonte: &Fonte) -> String {
    let mut s = String::from(
        "// Cargo.toml: reqwest = { version = \"0.12\", features = [\"blocking\", \"multipart\"] }\nfn main() -> Result<(), Box<dyn std::error::Error>> {\n",
    );
    if let Fonte::Multipart(campos) = fonte {
        s.push_str("    let form = reqwest::blocking::multipart::Form::new()");
        for (nome, campo) in campos {
            match campo {
                Campo::Texto(t) => s.push_str(&format!("\n        .text({}, {})", py(nome), py(t))),
                Campo::Arquivo(caminho, _) => {
                    s.push_str(&format!("\n        .file({}, {})?", py(nome), py(caminho)))
                }
            }
        }
        s.push_str(";\n");
    }
    s.push_str(&format!(
        "    let resposta = reqwest::blocking::Client::new()\n        .request(reqwest::Method::from_bytes(b{})?, {})\n",
        py(&p.metodo),
        py(&p.url)
    ));
    for (k, v) in headers(p, fonte) {
        s.push_str(&format!("        .header({}, {})\n", py(&k), py(&v)));
    }
    match fonte {
        Fonte::Arquivo(caminho) => {
            s.push_str(&format!("        .body(std::fs::read({})?)\n", py(caminho)))
        }
        Fonte::Multipart(_) => s.push_str("        .multipart(form)\n"),
        Fonte::Bytes => {}
    }
    s.push_str("        .send()?;\n    println!(\"{} {}\", resposta.status(), resposta.text()?);\n    Ok(())\n}");
    s
}
// #endregion
