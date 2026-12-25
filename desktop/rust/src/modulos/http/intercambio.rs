//! Importar e exportar: cURL → requisição, requisição montada → snippet (cURL, fetch,
//! Python), coleção do React (o mesmo JSON) e coleção do Postman v2.x → workspace.

use serde_json::{Map, Value};

use super::modelo::{
    self, Ambiente, ArquivoEscolhido, Auth, Banco, CampoForm, ConfigPasta, ConfigWorkspace, No,
    Par, Requisicao, Variavel,
};
use super::montagem::Pedido;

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
    let mut form: Vec<CampoForm> = Vec::new();
    let mut usar_get = false;
    while let Some(p) = iter.next() {
        let mut valor = |nome: &str| {
            iter.next()
                .ok_or_else(|| format!("Falta o valor de {nome}."))
        };
        match p.as_str() {
            "-X" | "--request" => r.method = valor(&p)?.to_uppercase(),
            "-H" | "--header" => {
                let h = valor(&p)?;
                let (k, v) = h.split_once(':').unwrap_or((&h, ""));
                r.headers.push(modelo::par(k.trim(), v.trim()));
            }
            "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-ascii"
            | "--data-urlencode" => dados.push(valor(&p)?),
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
                    let nome = caminho.rsplit('/').next().unwrap_or(&caminho).to_string();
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
    if !form.is_empty() {
        r.body_type = "form-data".into();
        r.form_data = form;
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
fn palavras(texto: &str) -> Result<Vec<String>, String> {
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
fn separar_query(r: &mut Requisicao) {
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
fn nome_da_url(url: &str) -> String {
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
fn aspas(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "'\\''"))
}

// Uma string do Python (o JSON serve: aspas duplas e os mesmos escapes)
fn py(texto: &str) -> String {
    Value::String(texto.to_string()).to_string()
}

// Recua as linhas depois da primeira
fn recuar(texto: &str, recuo: &str) -> String {
    texto.replace('\n', &format!("\n{recuo}"))
}
// #endregion

// #region Coleção (React e Postman)
// O que veio de um arquivo importado
pub struct Importado {
    pub workspaces: Vec<No>,
    pub globais: Vec<Variavel>,
    pub origem: &'static str,
    /// O que não foi importado como estava (auth não suportada, scripts descartados…).
    pub avisos: Vec<String>,
}

/// As auths que o AuraFetch sabe montar.
pub const AUTHS_SUPORTADAS: [&str; 6] = ["inherit", "none", "bearer", "basic", "apikey", "oauth2"];

// Lê um arquivo de coleção: o JSON do AuraFetch (React ou desktop) ou do Postman
pub fn importar(texto: &str) -> Result<Importado, String> {
    // Editores no Windows salvam com BOM: não faz parte do JSON
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let valor: Value = serde_json::from_str(texto).map_err(|e| {
        format!(
            "O arquivo não é um JSON válido (linha {}, coluna {}).",
            e.line(),
            e.column()
        )
    })?;
    if valor
        .get("info")
        .and_then(|i| i.get("schema"))
        .and_then(Value::as_str)
        .is_some_and(|s| s.contains("postman"))
    {
        let mut avisos = Vec::new();
        let mut w = de_postman(&valor, &mut avisos)?;
        // A coleção do Postman já começa pela pasta com o nome dela: o caminho parte dali
        if let Some(filhos) = w.children.as_mut() {
            sanear_auths(filhos, "", &mut avisos);
        }
        scripts_para_runner(std::slice::from_mut(&mut w), "", true, &mut avisos);
        return Ok(Importado {
            workspaces: vec![w],
            globais: Vec::new(),
            origem: "Postman",
            avisos,
        });
    }
    let banco = super::armazenamento::ler_texto(texto)?;
    // Nós soltos (pasta ou requisição na raiz) vão para um workspace novo
    let mut workspaces = Vec::new();
    let mut soltos = Vec::new();
    for no in banco.collection {
        if no.tipo == "workspace" {
            workspaces.push(no)
        } else {
            soltos.push(no)
        }
    }
    if !soltos.is_empty() {
        let mut w = modelo::novo_workspace("Importado");
        w.children = Some(soltos);
        workspaces.push(w);
    }
    if workspaces.is_empty() {
        return Err("O arquivo não tem workspaces, pastas nem requisições.".into());
    }
    let mut avisos = Vec::new();
    sanear_auths(&mut workspaces, "", &mut avisos);
    scripts_para_runner(&mut workspaces, "", false, &mut avisos);
    Ok(Importado {
        workspaces,
        globais: banco.globals,
        origem: "AuraFetch",
        avisos,
    })
}

// Junta o importado à coleção: workspaces novos com ids novos; globais com a mesma chave não mudam
pub fn juntar(banco: &mut Banco, importado: Importado) -> usize {
    let quantos = importado.workspaces.len();
    for w in importado.workspaces {
        let mut copia = modelo::duplicar_mantendo_nome(&w);
        // Mesmo nome de um que já existe: ganha " (2)", " (3)"… para dar para distinguir
        let existe = |nome: &str, banco: &Banco| banco.collection.iter().any(|x| x.name == nome);
        if existe(&copia.name, banco) {
            let base = copia.name.clone();
            let mut n = 2;
            while existe(&format!("{base} ({n})"), banco) {
                n += 1;
            }
            copia.name = format!("{base} ({n})");
        }
        banco.collection.push(copia);
    }
    for g in importado.globais {
        if !banco.globals.iter().any(|v| v.key == g.key) {
            banco.globals.push(Variavel {
                id: modelo::novo_id(),
                ..g
            });
        }
    }
    quantos
}

// O JSON para exportar, no formato do React ({collection, globals}); sem senhas e tokens,
// salvo `com_segredos`
pub fn exportar(
    banco: &Banco,
    so_workspace: Option<&str>,
    com_segredos: bool,
) -> Result<String, String> {
    let limpo;
    let banco = if com_segredos {
        banco
    } else {
        limpo = super::segredos::sem_segredos(banco);
        &limpo
    };
    let colecao: Vec<No> = match so_workspace {
        Some(id) => banco
            .collection
            .iter()
            .filter(|w| w.id == id)
            .cloned()
            .collect(),
        None => banco.collection.clone(),
    };
    serde_json::to_string_pretty(&Banco {
        collection: colecao,
        globals: banco.globals.clone(),
    })
    .map_err(|e| e.to_string())
}

// O teste de pasta/coleção do Postman (roda depois de cada requisição): fica como comentário
fn comentar_teste(onde: &str, codigo: &str, avisos: &mut Vec<String>) -> String {
    avisos.push(format!(
        "Script de teste de \"{onde}\" guardado como comentário no Runner (sem executar): o script precisa ser refeito como passos do Runner."
    ));
    let mut texto = String::from("# Script de teste da pasta (Postman), guardado sem executar:\n");
    for linha in codigo.lines() {
        texto.push_str(&format!("# {linha}\n"));
    }
    texto
}

// Comentário com as linhas que não deram para converter
fn comentar_restantes(linhas: &[String], recuo: &str) -> String {
    linhas
        .iter()
        .map(|l| format!("{recuo}# não convertido: {l}\n"))
        .collect()
}

// Converte os scripts guardados em passos do Runner da pasta (ou do workspace): os eventos
// das requisições do Postman viram extrações e asserções; o pre-request/setupScript da
// pasta vira "definir". Nada é executado; o texto original continua guardado.
fn scripts_para_runner(nos: &mut [No], pai: &str, postman: bool, avisos: &mut Vec<String>) {
    for no in nos.iter_mut() {
        if no.tipo == "request" {
            continue;
        }
        let caminho = if pai.is_empty() {
            no.name.clone()
        } else {
            format!("{pai} / {}", no.name)
        };
        // Abaixo do workspace o caminho começa do zero (como nos outros avisos)
        let caminho_filhos = if no.tipo == "workspace" {
            String::new()
        } else {
            caminho.clone()
        };
        if let Some(filhos) = no.children.as_mut() {
            scripts_para_runner(filhos, &caminho_filhos, postman, avisos);
        }
        // Já convertido, ou um arquivo do AuraFetch que já tem Runner (o export de antes da
        // marca): nada a refazer, e exportar → importar não duplica passos. No Postman o
        // Runner que existe aqui é só o comentário do teste da pasta, e a conversão segue.
        let (ja, tem_runner) = match no.tipo.as_str() {
            "folder" => no.folder_config.as_ref().map_or((false, false), |c| {
                (
                    c.scripts_convertidos == Some(true),
                    c.runner.as_ref().is_some_and(|t| !t.trim().is_empty()),
                )
            }),
            _ => no.workspace_config.as_ref().map_or((false, false), |c| {
                (
                    c.scripts_convertidos == Some(true),
                    c.runner.as_ref().is_some_and(|t| !t.trim().is_empty()),
                )
            }),
        };
        if ja || (tem_runner && !postman) {
            continue;
        }
        // Pre-request/setupScript da pasta: só "definir" vale fora de um passo
        let mut topo = String::new();
        let antigo = no
            .folder_config
            .as_ref()
            .and_then(|c| c.setup_script.clone())
            .filter(|t| !t.trim().is_empty());
        if let Some(codigo) = &antigo {
            let c = super::runner::converter_script(codigo);
            let (definir, resto): (Vec<String>, Vec<String>) = c
                .linhas
                .into_iter()
                .partition(|l| l.starts_with("definir "));
            let mut nao = c.nao_convertidas;
            nao.extend(resto);
            for l in &definir {
                topo.push_str(l);
                topo.push('\n');
            }
            topo.push_str(&comentar_restantes(&nao, ""));
            avisos.push(if nao.is_empty() {
                format!("Script da pasta \"{caminho}\" convertido em {} no Runner (guardado sem executar).", crate::compartilhado::texto::plural(definir.len(), "linha", "linhas"))
            } else {
                format!("Script da pasta \"{caminho}\": {} de {} linhas convertidas; o script precisa ser refeito como passos do Runner (o resto ficou comentado e guardado, sem executar).", definir.len(), definir.len() + nao.len())
            });
        }
        // Eventos das requisições diretas: um passo por requisição, na ordem
        let mut passos = String::new();
        let mut algum = false;
        for filho in no.children.as_deref().unwrap_or(&[]) {
            let Some(r) = filho.request.as_ref().filter(|_| filho.tipo == "request") else {
                continue;
            };
            let mut corpo = String::new();
            if let Some(eventos) = r.extra.get("postmanEvent") {
                for (ouvir, titulo) in [("prerequest", "pre-request"), ("test", "teste")] {
                    let Some(codigo) =
                        evento_postman(&serde_json::json!({ "event": eventos }), ouvir)
                    else {
                        continue;
                    };
                    algum = true;
                    let c = super::runner::converter_script(&codigo);
                    // No pre-request só "definir" faz sentido (ainda não há resposta)
                    let (validas, nao): (Vec<String>, Vec<String>) = if ouvir == "prerequest" {
                        let (d, resto): (Vec<String>, Vec<String>) = c
                            .linhas
                            .into_iter()
                            .partition(|l| l.starts_with("definir "));
                        let mut n = c.nao_convertidas;
                        n.extend(resto);
                        (d, n)
                    } else {
                        (c.linhas, c.nao_convertidas)
                    };
                    for l in &validas {
                        corpo.push_str(&format!("  {l}\n"));
                    }
                    corpo.push_str(&comentar_restantes(&nao, "  "));
                    let onde = if caminho_filhos.is_empty() {
                        filho.name.clone()
                    } else {
                        format!("{caminho_filhos} / {}", filho.name)
                    };
                    avisos.push(if nao.is_empty() {
                        format!("Script de {titulo} de \"{onde}\" convertido em passos do Runner ({}).", crate::compartilhado::texto::plural(validas.len(), "linha", "linhas"))
                    } else {
                        format!("Script de {titulo} de \"{onde}\": {} de {} linhas convertidas; o script precisa ser refeito como passos do Runner (o resto ficou comentado, sem executar).", validas.len(), validas.len() + nao.len())
                    });
                }
            }
            passos.push_str(&format!("\npasso {}\n{corpo}", filho.name));
        }
        if !algum && topo.is_empty() {
            continue;
        }
        let existente = match no.tipo.as_str() {
            "folder" => no.folder_config.as_ref().and_then(|c| c.runner.clone()),
            _ => no.workspace_config.as_ref().and_then(|c| c.runner.clone()),
        }
        .unwrap_or_default();
        let texto = format!(
            "# Convertido dos scripts antigos (nada foi executado). Revise os passos;\n# o que não deu para converter ficou comentado.\n{existente}{topo}{}",
            if algum { passos } else { String::new() }
        );
        match no.tipo.as_str() {
            "folder" => {
                let c = no.folder_config.get_or_insert_with(Default::default);
                c.runner = Some(texto);
                c.scripts_convertidos = Some(true);
            }
            _ => {
                let c = no.workspace_config.get_or_insert_with(Default::default);
                c.runner = Some(texto);
                c.scripts_convertidos = Some(true);
            }
        }
    }
}

// Auth que o AuraFetch não monta vira "Nenhuma" com aviso (nunca "Herdar": herdaria o
// token de outro lugar sem o usuário escolher)
fn sanear_auths(nos: &mut [No], pai: &str, avisos: &mut Vec<String>) {
    for no in nos {
        let caminho = if pai.is_empty() {
            no.name.clone()
        } else {
            format!("{pai} / {}", no.name)
        };
        if let Some(r) = no.request.as_mut() {
            let metodo = r.method.to_uppercase();
            if metodo != "WS" && !super::montagem::METODOS_HTTP.contains(&metodo.as_str()) {
                avisos.push(format!(
                    "Método {} não suportado em \"{caminho}\": ficou GET.",
                    crate::compartilhado::texto::valor(&r.method)
                ));
                r.method = "GET".into();
            } else {
                r.method = metodo;
            }
        }
        let auths = [
            no.request.as_mut().map(|r| &mut r.auth),
            no.folder_config.as_mut().map(|c| &mut c.auth),
        ];
        for auth in auths.into_iter().flatten() {
            if !AUTHS_SUPORTADAS.contains(&auth.tipo.as_str()) {
                avisos.push(format!(
                    "Auth {} não suportada em \"{caminho}\": ficou Nenhuma (configure à mão).",
                    crate::compartilhado::texto::valor(&auth.tipo)
                ));
                *auth = Auth {
                    tipo: "none".into(),
                    ..Default::default()
                };
            }
        }
        if let Some(filhos) = no.children.as_mut() {
            sanear_auths(filhos, &caminho, avisos);
        }
    }
}

// As variáveis (key/value) de uma coleção ou pasta do Postman
fn variaveis_postman(v: &Value) -> Vec<Variavel> {
    v.get("variable")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|x| {
            let chave = x.get("key").and_then(Value::as_str)?;
            Some(Variavel {
                id: modelo::novo_id(),
                key: chave.into(),
                value: texto_de(x.get("value")),
            })
        })
        .collect()
}

// Converte uma coleção do Postman (v2.0/v2.1) num workspace
fn de_postman(v: &Value, avisos: &mut Vec<String>) -> Result<No, String> {
    let nome = v
        .pointer("/info/name")
        .and_then(Value::as_str)
        .unwrap_or("Postman");
    let mut w = modelo::novo_workspace(nome);
    // As variáveis da coleção viram o ambiente do workspace
    let variaveis = variaveis_postman(v);
    let ambiente = Ambiente {
        id: modelo::novo_id(),
        name: format!("{nome} (variáveis)"),
        variables: variaveis,
    };
    w.workspace_config = Some(ConfigWorkspace {
        active_environment_id: Some(ambiente.id.clone()),
        environments: vec![ambiente],
        ..Default::default()
    });
    // Auth e script da coleção ficam numa pasta com tudo dentro (a pasta passa às requisições)
    let teste = evento_postman(v, "test").map(|t| comentar_teste(nome, &t, avisos));
    let filhos = itens_postman(v.get("item"), nome, avisos)?;
    let auth = v.get("auth").map(auth_postman);
    let script = script_postman(v);
    if auth.as_ref().is_some_and(|a| a.tipo != "none") || script.is_some() {
        let mut pasta = modelo::nova_pasta(nome);
        pasta.children = Some(filhos);
        pasta.folder_config = Some(ConfigPasta {
            auth: auth.unwrap_or_default(),
            setup_script: script,
            runner: teste,
            ..Default::default()
        });
        w.children = Some(vec![pasta]);
    } else {
        w.children = Some(filhos);
        if let Some(c) = w.workspace_config.as_mut() {
            c.runner = teste;
        }
    }
    Ok(w)
}

// Os itens (pastas e requisições) do Postman
fn itens_postman(
    itens: Option<&Value>,
    pai: &str,
    avisos: &mut Vec<String>,
) -> Result<Vec<No>, String> {
    let mut saida = Vec::new();
    for item in itens.and_then(Value::as_array).into_iter().flatten() {
        let nome = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Sem nome");
        let caminho = format!("{pai} / {nome}");
        if item.get("item").is_some() {
            let teste = evento_postman(item, "test").map(|t| comentar_teste(&caminho, &t, avisos));
            let mut pasta = modelo::nova_pasta(nome);
            pasta.children = Some(itens_postman(item.get("item"), &caminho, avisos)?);
            let variaveis = variaveis_postman(item);
            let auth = item.get("auth").map(auth_postman);
            pasta.folder_config = Some(ConfigPasta {
                auth: auth.unwrap_or_else(|| Auth {
                    tipo: "inherit".into(),
                    ..Default::default()
                }),
                setup_script: script_postman(item),
                runner: teste,
                variables: (!variaveis.is_empty()).then_some(variaveis),
                ..Default::default()
            });
            saida.push(pasta);
        } else if let Some(req) = item.get("request") {
            saida.push(requisicao_postman(nome, req, item));
        }
    }
    Ok(saida)
}

// Uma requisição do Postman
fn requisicao_postman(nome: &str, req: &Value, item: &Value) -> No {
    let mut no = modelo::nova_requisicao(nome);
    let r = no.request.get_or_insert_with(Default::default);
    if let Some(texto) = req.as_str() {
        r.url = texto.into();
        separar_query(r);
        return no;
    }
    r.method = req
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("GET")
        .to_uppercase();
    let url = req.get("url");
    r.url = match url {
        Some(Value::String(s)) => s.clone(),
        Some(u) => u
            .get("raw")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        None => String::new(),
    };
    separar_query(r);
    // Desligados na query do Postman continuam desligados
    if let Some(query) = url.and_then(|u| u.get("query")).and_then(Value::as_array) {
        r.query_params = query.iter().map(par_postman).collect();
    }
    if let Some(variaveis) = url
        .and_then(|u| u.get("variable"))
        .and_then(Value::as_array)
    {
        r.params = variaveis.iter().map(par_postman).collect();
    }
    r.headers = req
        .get("header")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(par_postman)
        .collect();
    r.auth = req.get("auth").map(auth_postman).unwrap_or_else(|| Auth {
        tipo: "inherit".into(),
        ..Default::default()
    });
    if let Some(corpo) = req.get("body") {
        match corpo.get("mode").and_then(Value::as_str).unwrap_or("") {
            "raw" => {
                r.body_type = match corpo
                    .pointer("/options/raw/language")
                    .and_then(Value::as_str)
                {
                    Some("xml") => "xml",
                    Some("json") => "json",
                    // Sem linguagem, o Postman manda texto
                    _ => "text",
                }
                .into();
                r.body = texto_de(corpo.get("raw"));
            }
            "urlencoded" | "formdata" => {
                let modo = corpo.get("mode").and_then(Value::as_str).unwrap_or("");
                r.body_type = if modo == "urlencoded" {
                    "urlencoded"
                } else {
                    "form-data"
                }
                .into();
                r.form_data = corpo
                    .get(modo)
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .map(|c| {
                        let p = par_postman(c);
                        let arquivo = c.get("type").and_then(Value::as_str) == Some("file");
                        let caminho = texto_de(c.get("src"));
                        CampoForm {
                            id: p.id,
                            key: p.key,
                            value: if arquivo { String::new() } else { p.value },
                            enabled: p.enabled,
                            tipo: if arquivo { "file" } else { "text" }.into(),
                            file_info: arquivo.then(|| ArquivoEscolhido {
                                name: caminho.rsplit('/').next().unwrap_or("").into(),
                                path: caminho,
                            }),
                            ..Default::default()
                        }
                    })
                    .collect();
            }
            "graphql" => {
                r.body_type = "graphql".into();
                r.graphql_query = Some(texto_de(corpo.pointer("/graphql/query")));
                r.graphql_variables = Some(texto_de(corpo.pointer("/graphql/variables")));
            }
            "file" => {
                r.body_type = "binary".into();
                let caminho = texto_de(corpo.pointer("/file/src"));
                r.binary_file = (!caminho.is_empty()).then(|| ArquivoEscolhido {
                    name: caminho.rsplit('/').next().unwrap_or("").into(),
                    path: caminho,
                });
            }
            _ => r.body_type = "none".into(),
        }
    } else {
        r.body_type = "none".into();
    }
    // Scripts por requisição ficam guardados (o AuraFetch roda os da pasta)
    if let Some(eventos) = item.get("event") {
        r.extra.insert("postmanEvent".into(), eventos.clone());
    }
    no
}

// Um par chave/valor do Postman (disabled → desligado)
fn par_postman(v: &Value) -> Par {
    Par {
        id: modelo::novo_id(),
        key: texto_de(v.get("key")),
        value: texto_de(v.get("value")),
        enabled: !v.get("disabled").and_then(Value::as_bool).unwrap_or(false),
    }
}

// A auth do Postman (bearer, basic, apikey, oauth2, noauth)
fn auth_postman(v: &Value) -> Auth {
    let tipo = v.get("type").and_then(Value::as_str).unwrap_or("noauth");
    // v2.1: lista de {key, value}; v2.0: objeto
    let campo = |nome: &str| -> Option<String> {
        match v.get(tipo) {
            Some(Value::Array(lista)) => lista
                .iter()
                .find(|x| x.get("key").and_then(Value::as_str) == Some(nome))
                .map(|x| texto_de(x.get("value"))),
            Some(Value::Object(o)) => o.get(nome).map(|x| texto_de(Some(x))),
            _ => None,
        }
    };
    match tipo {
        "bearer" => Auth {
            tipo: "bearer".into(),
            token: campo("token"),
            ..Default::default()
        },
        "basic" => Auth {
            tipo: "basic".into(),
            username: campo("username"),
            password: campo("password"),
            ..Default::default()
        },
        "apikey" => Auth {
            tipo: "apikey".into(),
            api_key_key: campo("key"),
            api_key_value: campo("value"),
            api_key_in: Some(
                if campo("in").as_deref() == Some("query") {
                    "query"
                } else {
                    "header"
                }
                .into(),
            ),
            ..Default::default()
        },
        "oauth2" => Auth {
            tipo: "oauth2".into(),
            oauth2_config: Some(modelo::OAuth2 {
                access_token: campo("accessToken").unwrap_or_default(),
                ..Default::default()
            }),
            ..Default::default()
        },
        "noauth" => Auth {
            tipo: "none".into(),
            ..Default::default()
        },
        // Não suportada: guarda o nome (sanear_auths troca por Nenhuma e avisa)
        outro => Auth {
            tipo: outro.into(),
            ..Default::default()
        },
    }
}

// O script "prerequest" de uma coleção ou pasta do Postman
fn script_postman(v: &Value) -> Option<String> {
    evento_postman(v, "prerequest")
}

// O código de um evento do Postman ("prerequest" ou "test"), se tiver alguma linha
fn evento_postman(v: &Value, ouvir: &str) -> Option<String> {
    let eventos = v.get("event")?.as_array()?;
    let pre = eventos
        .iter()
        .find(|e| e.get("listen").and_then(Value::as_str) == Some(ouvir))?;
    let linhas = pre.pointer("/script/exec")?;
    let texto = match linhas {
        Value::Array(l) => l
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("\n"),
        Value::String(s) => s.clone(),
        _ => return None,
    };
    (!texto.trim().is_empty()).then_some(texto)
}

// O texto de um valor qualquer do JSON (número vira texto)
fn texto_de(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(outro) => outro.to_string(),
    }
}
// #endregion

// #region Auxiliares
// O valor de um header (sem diferenciar maiúsculas)
fn cabecalho(headers: &[Par], nome: &str) -> Option<String> {
    headers
        .iter()
        .find(|h| h.key.eq_ignore_ascii_case(nome))
        .map(|h| h.value.clone())
}

// Desfaz o %XX e o + da query
fn decodificar(texto: &str) -> String {
    let bytes = texto.replace('+', " ").into_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"),
                16,
            ) {
                saida.push(b);
                i += 3;
                continue;
            }
        }
        saida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn curl_do_navegador() {
        let r = de_curl(
            "curl 'https://api.x.com/v1/users?page=2&q=a%20b' \\\n  -H 'Accept: application/json' \\\n  -H 'Authorization: Bearer abc' \\\n  --data-raw '{\"n\":1}'",
        )
        .unwrap();
        assert_eq!(r.method, "POST");
        assert_eq!(r.url, "https://api.x.com/v1/users");
        assert_eq!(
            (
                r.query_params[1].key.as_str(),
                r.query_params[1].value.as_str()
            ),
            ("q", "a b")
        );
        assert_eq!(r.auth.tipo, "bearer");
        assert_eq!(r.auth.token.as_deref(), Some("abc"));
        assert_eq!(r.headers.len(), 1);
        assert_eq!(
            (r.body_type.as_str(), r.body.as_str()),
            ("json", "{\"n\":1}")
        );
        assert_eq!(r.name, "v1/users");
    }

    #[test]
    fn curl_form_e_basic() {
        let r =
            de_curl("curl -X PUT -u eu:s3 -F 'nome=Ana' -F foto=@/tmp/f.png http://h/up").unwrap();
        assert_eq!((r.method.as_str(), r.auth.tipo.as_str()), ("PUT", "basic"));
        assert_eq!(r.body_type, "form-data");
        assert_eq!(
            r.form_data[1].file_info.as_ref().unwrap().path,
            "/tmp/f.png"
        );
        let r = de_curl("curl http://h/f -d a=1 -d b=x%20y").unwrap();
        assert_eq!(
            (r.body_type.as_str(), r.form_data[1].value.as_str()),
            ("urlencoded", "x y")
        );
        assert!(de_curl("wget http://x").is_err());
        assert!(
            de_curl("curl -X GET ftp://x/y")
                .unwrap_err()
                .starts_with("O cURL usa ftp://")
        );
        assert!(de_curl("curl 'http://x").is_err());
        assert!(de_curl("curl -H").is_err());
    }

    #[test]
    fn snippets() {
        let p = Pedido {
            metodo: "POST".into(),
            url: "http://h/x".into(),
            headers: vec![("Content-Type".into(), "application/json".into())],
            corpo: b"{\"a\":\"it's\"}".to_vec(),
            sem_valor: vec![],
        };
        let c = para_curl(&p);
        assert!(c.contains("--data-raw '{\"a\":\"it'\\''s\"}'"), "{c}");
        // O curl gerado volta igual pelo importador
        let r = de_curl(&c).unwrap();
        assert_eq!(r.body, "{\"a\":\"it's\"}");
        assert!(para_fetch(&p).contains("\"Content-Type\": \"application/json\""));
        assert!(para_python(&p).contains("requests.request(\"POST\", url"));
    }

    #[test]
    fn exportar_e_reimportar_nao_reconverte() {
        let texto = r#"{
          "info": {"name": "Loja", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
          "item": [{"name": "Fluxo", "event": [{"listen": "prerequest", "script": {"exec": ["pm.environment.set('a', '1');"]}}],
            "item": [{"name": "Login", "request": {"method": "POST", "url": "http://h/login"},
             "event": [{"listen": "test", "script": {"exec": ["pm.response.to.have.status(200);", "console.log(1);"]}}]}]}]
        }"#;
        let mut i = importar(texto).unwrap();
        // O usuário reescreve o Runner da pasta; o da coleção fica como veio
        let fluxo = i.workspaces[0].children.as_ref().unwrap()[0].clone();
        assert_eq!(fluxo.name, "Fluxo");
        let mut banco = Banco {
            collection: i.workspaces.clone(),
            globals: Vec::new(),
        };
        let pasta = modelo::achar_mut(&mut banco.collection, &fluxo.id).unwrap();
        pasta.folder_config.as_mut().unwrap().runner = Some("passo Login\npasso Login\n".into());
        let antes = banco.collection.clone();
        // Ida e volta duas vezes: o Runner (e os avisos) não mudam
        for _ in 0..2 {
            let json = exportar(&banco, None, true).unwrap();
            i = importar(&json).unwrap();
            assert!(
                i.avisos.iter().all(|a| !a.contains("linhas convertidas")),
                "{:?}",
                i.avisos
            );
            let runner = |nos: &[No]| {
                let mut saida = Vec::new();
                fn junta(n: &No, saida: &mut Vec<Option<String>>) {
                    saida.push(n.folder_config.as_ref().and_then(|c| c.runner.clone()));
                    saida.push(n.workspace_config.as_ref().and_then(|c| c.runner.clone()));
                    for f in n.children.as_deref().unwrap_or(&[]) {
                        junta(f, saida);
                    }
                }
                for n in nos {
                    junta(n, &mut saida);
                }
                saida
            };
            assert_eq!(runner(&i.workspaces), runner(&antes));
            banco.collection = i.workspaces.clone();
        }
        // Um export antigo (sem a marca), com Runner e o script: também não reconverte
        let mut velho = antes.clone();
        fn tira(n: &mut No) {
            if let Some(c) = n.folder_config.as_mut() {
                c.scripts_convertidos = None;
            }
            if let Some(c) = n.workspace_config.as_mut() {
                c.scripts_convertidos = None;
            }
            for f in n.children.as_deref_mut().unwrap_or(&mut []) {
                tira(f);
            }
        }
        velho.iter_mut().for_each(tira);
        let json = exportar(
            &Banco {
                collection: velho,
                globals: Vec::new(),
            },
            None,
            true,
        )
        .unwrap();
        let i = importar(&json).unwrap();
        assert!(
            i.avisos.iter().all(|a| !a.contains("convertid")),
            "{:?}",
            i.avisos
        );
    }

    #[test]
    fn scripts_viram_passos_do_runner() {
        let texto = r#"{
          "info": {"name": "Loja", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
          "item": [
            {"name": "Login", "request": {"method": "POST", "url": "http://h/login"},
             "event": [{"listen": "test", "script": {"exec": [
                "pm.test('ok', function () {",
                "  pm.expect(pm.response.code).to.equal(200);",
                "});",
                "pm.environment.set(\"token\", pm.response.json().token);",
                "console.log('oi');"
             ]}}]},
            {"name": "Perfil", "request": {"method": "GET", "url": "http://h/me"}}
          ]
        }"#;
        let i = importar(texto).unwrap();
        let runner = i.workspaces[0]
            .workspace_config
            .as_ref()
            .unwrap()
            .runner
            .clone()
            .unwrap();
        assert!(runner.contains("passo Login\n  espera status = 200\n  token = json $.token -> ambiente\n  # não convertido: console.log('oi');\n"), "{runner}");
        assert!(runner.contains("\npasso Perfil\n"), "{runner}");
        // O texto gerado é um Runner válido
        assert!(
            crate::modulos::http::runner::analisar(&runner).is_ok(),
            "{:?}",
            crate::modulos::http::runner::analisar(&runner)
        );
        let avisos = i.avisos.join("\n");
        assert!(avisos.contains("Script de teste de \"Login\": 2 de 3 linhas convertidas; o script precisa ser refeito como passos do Runner"), "{avisos}");
        // O texto original continua guardado na requisição (sem executar)
        let login = &i.workspaces[0].children.as_ref().unwrap()[0];
        assert!(
            login
                .request
                .as_ref()
                .unwrap()
                .extra
                .contains_key("postmanEvent")
        );
        // React: setupScript da pasta vira "definir" + comentário
        let react = r#"{"collection": [{"id": "w", "name": "W", "type": "workspace", "children": [
            {"id": "p", "name": "Auth", "type": "folder", "folderConfig": {"auth": {"type": "none"},
             "setupScript": "aurafetch.setEnv('base', 'http://x');\nconst r = await fetch('{{base}}/login');"}, "children": []}]}]}"#;
        let i = importar(react).unwrap();
        let pasta = &i.workspaces[0].children.as_ref().unwrap()[0];
        let runner = pasta
            .folder_config
            .as_ref()
            .unwrap()
            .runner
            .clone()
            .unwrap();
        assert!(runner.contains("definir base = \"http://x\" -> ambiente\n# não convertido: const r = await fetch('{{base}}/login');"), "{runner}");
        assert!(
            pasta.folder_config.as_ref().unwrap().setup_script.is_some(),
            "o script antigo fica guardado"
        );
        assert!(
            i.avisos[0].starts_with("Script da pasta \"Auth\": 1 de 2 linhas convertidas"),
            "{:?}",
            i.avisos
        );
    }

    #[test]
    fn bom_metodo_e_nome_repetido() {
        let json = "\u{feff}{\"collection\": [{\"id\": \"w\", \"name\": \"W\", \"type\": \"workspace\", \"children\": [{\"id\": \"r\", \"name\": \"R\", \"type\": \"request\", \"request\": {\"id\": \"r\", \"name\": \"R\", \"method\": \"foo\", \"url\": \"http://h\"}}]}]}";
        let i = importar(json).expect("BOM aceito");
        assert_eq!(
            i.workspaces[0].children.as_ref().unwrap()[0]
                .request
                .as_ref()
                .unwrap()
                .method,
            "GET"
        );
        assert!(
            i.avisos
                .iter()
                .any(|a| a.starts_with("Método \"foo\" não suportado em \"W / R\""))
                || i.avisos.iter().any(|a| a.contains("foo")),
            "{:?}",
            i.avisos
        );
        let mut banco = Banco::default();
        juntar(&mut banco, importar(json).unwrap());
        juntar(&mut banco, importar(json).unwrap());
        juntar(&mut banco, importar(json).unwrap());
        let nomes: Vec<&str> = banco.collection.iter().map(|w| w.name.as_str()).collect();
        assert_eq!(nomes, ["W", "W (2)", "W (3)"]);
    }

    #[test]
    fn postman_avisa_o_que_fica_de_fora() {
        let texto = r#"{
          "info": {"name": "C", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
          "auth": {"type": "bearer", "bearer": [{"key": "token", "value": "tok-colecao"}]},
          "event": [{"listen": "test", "script": {"exec": ["pm.test('x', () => {});"]}}],
          "item": [
            {"name": "Pasta A", "variable": [{"key": "rota", "value": "echo"}], "item": [
              {"name": "Digest", "request": {"method": "GET", "url": "http://h/{{rota}}",
                "auth": {"type": "digest", "digest": [{"key": "username", "value": "u"}]}},
               "event": [{"listen": "test", "script": {"exec": ["1"]}}]},
              {"name": "Raw", "request": {"method": "POST", "url": "http://h", "body": {"mode": "raw", "raw": "oi"}}}
            ]}
          ]
        }"#;
        let i = importar(texto).unwrap();
        let w = &i.workspaces[0];
        let raiz = &w.children.as_ref().unwrap()[0];
        let pasta = &raiz.children.as_ref().unwrap()[0];
        let vars = pasta
            .folder_config
            .as_ref()
            .unwrap()
            .variables
            .as_ref()
            .unwrap();
        assert_eq!(
            (vars[0].key.as_str(), vars[0].value.as_str()),
            ("rota", "echo")
        );
        let filhos = pasta.children.as_ref().unwrap();
        assert_eq!(
            filhos[0].request.as_ref().unwrap().auth.tipo,
            "none",
            "nunca herda o Bearer"
        );
        assert_eq!(
            filhos[1].request.as_ref().unwrap().body_type,
            "text",
            "raw sem linguagem é texto"
        );
        let avisos = i.avisos.join("\n");
        assert!(
            avisos.contains("Auth digest não suportada em \"C / Pasta A / Digest\""),
            "{avisos}"
        );
        assert!(
            avisos.contains("Script de teste de \"C\" guardado como comentário no Runner"),
            "{avisos}"
        );
        assert!(
            avisos.contains("Script de teste de \"C / Pasta A / Digest\": 0 de 1 linhas convertidas; o script precisa ser refeito como passos do Runner"),
            "{avisos}"
        );
        // Workspace JSON com auth hawk: Nenhuma com aviso
        let json = r#"{"collection": [{"id": "w", "name": "W", "type": "workspace", "children": [
            {"id": "r", "name": "R", "type": "request", "request": {"id": "r", "name": "R", "method": "GET", "url": "http://h", "auth": {"type": "hawk"}}}]}]}"#;
        let i = importar(json).unwrap();
        assert_eq!(
            i.workspaces[0].children.as_ref().unwrap()[0]
                .request
                .as_ref()
                .unwrap()
                .auth
                .tipo,
            "none"
        );
        assert!(
            i.avisos[0].starts_with("Auth hawk não suportada em \"W / R\""),
            "{:?}",
            i.avisos
        );
    }

    #[test]
    fn postman_v21() {
        let texto = r#"{
          "info": {"name": "Loja", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
          "auth": {"type": "bearer", "bearer": [{"key": "token", "value": "{{tk}}"}]},
          "event": [{"listen": "prerequest", "script": {"exec": ["pm.environment.set('a', 1);"]}}],
          "variable": [{"key": "base", "value": "http://h"}],
          "item": [
            {"name": "Pedidos", "item": [
              {"name": "Criar", "request": {"method": "POST", "header": [{"key": "X", "value": "1", "disabled": true}],
                "url": {"raw": "{{base}}/pedidos/:id?x=1", "query": [{"key": "x", "value": "1"}], "variable": [{"key": "id", "value": "9"}]},
                "body": {"mode": "urlencoded", "urlencoded": [{"key": "a", "value": "b"}]}}}
            ]},
            {"name": "Status", "request": "{{base}}/status"}
          ]
        }"#;
        let i = importar(texto).unwrap();
        assert_eq!(i.origem, "Postman");
        let w = &i.workspaces[0];
        assert_eq!(w.name, "Loja");
        assert_eq!(
            w.workspace_config.as_ref().unwrap().environments[0].variables[0].key,
            "base"
        );
        let raiz = &w.children.as_ref().unwrap()[0];
        assert_eq!(
            raiz.folder_config.as_ref().unwrap().auth.token.as_deref(),
            Some("{{tk}}")
        );
        assert!(
            raiz.folder_config
                .as_ref()
                .unwrap()
                .setup_script
                .as_deref()
                .unwrap()
                .contains("pm.environment")
        );
        let pedidos = &raiz.children.as_ref().unwrap()[0];
        let criar = pedidos.children.as_ref().unwrap()[0]
            .request
            .as_ref()
            .unwrap();
        assert_eq!(criar.url, "{{base}}/pedidos/:id");
        assert_eq!(criar.params[0].value, "9");
        assert!(!criar.headers[0].enabled);
        assert_eq!(
            (criar.body_type.as_str(), criar.form_data[0].value.as_str()),
            ("urlencoded", "b")
        );
        assert_eq!(criar.auth.tipo, "inherit");
        let status = raiz.children.as_ref().unwrap()[1].request.as_ref().unwrap();
        assert_eq!(status.url, "{{base}}/status");
    }

    #[test]
    fn react_ida_e_volta() {
        let mut banco = Banco {
            collection: vec![modelo::novo_workspace("A")],
            globals: vec![Variavel {
                id: "g".into(),
                key: "k".into(),
                value: "1".into(),
            }],
        };
        let texto = exportar(&banco, None, true).unwrap();
        let i = importar(&texto).unwrap();
        assert_eq!(i.origem, "AuraFetch");
        assert_eq!(juntar(&mut banco, i), 1);
        assert_eq!(banco.collection.len(), 2);
        assert_ne!(banco.collection[0].id, banco.collection[1].id);
        assert_eq!(
            banco.collection[1].name, "A (2)",
            "reimportado ganha sufixo (QA r12)"
        );
        assert_eq!(banco.globals.len(), 1);
        // Lista solta de requisições vira um workspace
        let r = serde_json::to_string(&vec![modelo::nova_requisicao("x")]).unwrap();
        assert_eq!(importar(&r).unwrap().workspaces[0].name, "Importado");
        assert!(importar("{").is_err());
        assert!(importar("[]").is_err());
    }
}
