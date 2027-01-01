#[allow(unused_imports)]
use super::*;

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
    let mut i = importar_bruto(texto)?;
    // Scripts vindos de arquivo nunca chegam ligados: o usuário liga depois de ler
    let mut tinha = false;
    for w in &mut i.workspaces {
        if let Some(c) = w.workspace_config.as_mut()
            && c.scripts_enabled.take() == Some(true)
        {
            tinha = tinha || arvore_tem_script(w);
        }
    }
    // Arquivo do disco no corpo, proxy e TLS sem verificação vindos de fora não são usados
    let mut tirados = Vec::new();
    for w in &mut i.workspaces {
        tirar_caminhos(w, &mut tirados);
    }
    let (oauth, tirados): (Vec<String>, Vec<String>) = tirados.into_iter().partition(|t| t.starts_with("aviso:"));
    for a in oauth {
        i.avisos.push(a["aviso:".len()..].to_string());
    }
    let (opcoes, arquivos): (Vec<String>, Vec<String>) =
        tirados.into_iter().partition(|t| t.starts_with("proxy de ") || t.starts_with("TLS sem"));
    if !arquivos.is_empty() {
        i.avisos.push(format!(
            "Arquivos do disco no corpo não vêm junto: escolha de novo antes de enviar ({}: {}).",
            arquivos.len(),
            arquivos.join(", ")
        ));
    }
    if !opcoes.is_empty() {
        i.avisos.push(format!(
            "Opções do arquivo que mudam o caminho do envio foram desligadas (configure de novo se confiar): {}.",
            opcoes.join(", ")
        ));
    }
    if !i.globais.is_empty() {
        let nomes: Vec<&str> = i.globais.iter().map(|v| v.key.as_str()).collect();
        i.avisos.push(format!("Variáveis globais do arquivo (valem em todos os workspaces): {}.", nomes.join(", ")));
    }
    if tinha {
        i.avisos.push("Os scripts do arquivo vieram desligados: leia o que eles fazem antes de ligar (podem enviar variáveis para outros endereços).".into());
    }
    Ok(i)
}

// Algum script (de antes ou de depois) na árvore?
fn arvore_tem_script(no: &No) -> bool {
    let cheio = |t: &Option<String>| t.as_deref().is_some_and(|t| !t.trim().is_empty());
    no.request.as_ref().is_some_and(|r| cheio(&r.pre_request_script) || cheio(&r.post_response_script))
        || no.folder_config.as_ref().is_some_and(|c| cheio(&c.pre_request_script) || cheio(&c.post_response_script))
        || no.children.as_deref().unwrap_or(&[]).iter().any(arvore_tem_script)
}

// Apaga os caminhos de arquivo (binary e form-data) da árvore, guardando os nomes
fn tirar_caminhos(no: &mut No, nomes: &mut Vec<String>) {
    // Chaves e valores de uma linha só: quebra de linha e tab de fora viram espaço (senão,
    // relidos no editor, viram outro campo, outro header ou um "@arquivo")
    let limpar = |t: &mut String| {
        if t.contains(|c: char| c.is_control()) {
            *t = t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        }
    };
    // Na chave, o separador do editor (= nos campos, : nos headers) também sai: senão a chave
    // "b = @/arquivo" vira um campo de arquivo ao reler
    let sem_separador = |t: &mut String, sep: char| {
        if t.contains(sep) {
            *t = t.replace(sep, "_");
        }
    };
    let limpar_pares = |ps: &mut Vec<Par>, sep: char| {
        for p in ps {
            limpar(&mut p.key);
            limpar(&mut p.value);
            sem_separador(&mut p.key, sep);
        }
    };
    if let Some(h) = no.folder_config.as_mut().and_then(|c| c.headers.as_mut()) {
        limpar_pares(h, ':');
    }
    if let Some(r) = no.request.as_mut() {
        limpar_pares(&mut r.headers, ':');
        limpar_pares(&mut r.query_params, '=');
        limpar_pares(&mut r.params, '=');
        for c in &mut r.form_data {
            limpar(&mut c.key);
            limpar(&mut c.value);
            sem_separador(&mut c.key, '=');
        }
        // OAuth2: o client secret iria para a URL de token do arquivo
        if let Some(o) = r.auth.oauth2_config.as_ref().filter(|o| !o.access_token_url.trim().is_empty()) {
            nomes.push(format!("aviso:\"{}\" pede token OAuth2 em {} (confira antes de \"Obter token\")", no.name, o.access_token_url.trim()));
        }
        // Proxy e TLS sem verificação vindos de fora mudam para onde (e como) o pedido vai: saem
        if r.options.proxy.take().is_some_and(|p| !p.trim().is_empty()) {
            nomes.push(format!("proxy de \"{}\"", no.name));
        }
        if r.options.insecure_tls.take() == Some(true) {
            nomes.push(format!("TLS sem verificação de \"{}\"", no.name));
        }
        if let Some(a) = r.binary_file.as_mut()
            && !a.path.is_empty()
        {
            nomes.push(a.name.clone());
            a.path.clear();
        }
        for c in &mut r.form_data {
            if let Some(a) = c.file_info.as_mut()
                && !a.path.is_empty()
            {
                nomes.push(a.name.clone());
                a.path.clear();
            }
        }
    }
    for f in no.children.as_deref_mut().unwrap_or(&mut []) {
        tirar_caminhos(f, nomes);
    }
}

// Lê o arquivo no formato que ele for (AuraFetch, Postman, Insomnia, OpenAPI)
fn importar_bruto(texto: &str) -> Result<Importado, String> {
    // Editores no Windows salvam com BOM: não faz parte do JSON
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let valor: Value = match serde_json::from_str(texto) {
        Ok(v) => v,
        Err(e) => {
            // OpenAPI/Swagger em YAML
            let yaml = serde_yaml::from_str::<Value>(texto)
                .ok()
                .filter(|v| v.get("openapi").is_some() || v.get("swagger").is_some());
            match yaml {
                Some(v) => v,
                None => {
                    return Err(format!(
                        "O arquivo não é um JSON válido (linha {}, coluna {}).",
                        e.line(),
                        e.column().max(1)
                    ));
                }
            }
        }
    };
    if valor.get("openapi").is_some() || valor.get("swagger").is_some() {
        let mut avisos = Vec::new();
        let w = de_openapi(&valor, &mut avisos)?;
        return Ok(Importado {
            workspaces: vec![w],
            globais: Vec::new(),
            origem: if valor.get("swagger").is_some() {
                "Swagger 2"
            } else {
                "OpenAPI"
            },
            avisos,
        });
    }
    if valor.get("_type").and_then(Value::as_str) == Some("export")
        && valor.get("resources").is_some()
    {
        let mut avisos = Vec::new();
        let mut workspaces = de_insomnia(&valor, &mut avisos)?;
        sanear_auths(&mut workspaces, "", &mut avisos);
        return Ok(Importado {
            workspaces,
            globais: Vec::new(),
            origem: "Insomnia",
            avisos,
        });
    }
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
    let banco = crate::modulos::http::armazenamento::ler_texto(texto)?;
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
        limpo = crate::modulos::http::segredos::sem_segredos(banco);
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
pub(super) fn comentar_teste(onde: &str, codigo: &str, avisos: &mut Vec<String>) -> String {
    avisos.push(format!(
        "Script de teste de \"{onde}\" também ficou como comentário no Runner; o original está na aba Scripts e roda com os scripts ligados."
    ));
    let mut texto = String::from("# Script de teste da pasta (Postman), guardado sem executar:\n");
    for linha in codigo.lines() {
        texto.push_str(&format!("# {linha}\n"));
    }
    texto
}

// Comentário com as linhas que não deram para converter
pub(super) fn comentar_restantes(linhas: &[String], recuo: &str) -> String {
    linhas
        .iter()
        .map(|l| format!("{recuo}# não convertido: {l}\n"))
        .collect()
}

// Converte os scripts guardados em passos do Runner da pasta (ou do workspace): os eventos
// das requisições do Postman viram extrações e asserções; o pre-request/setupScript da
// pasta vira "definir". Nada é executado; o texto original continua guardado.
pub(super) fn scripts_para_runner(
    nos: &mut [No],
    pai: &str,
    postman: bool,
    avisos: &mut Vec<String>,
) {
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
            let c = crate::modulos::http::runner::converter_script(codigo);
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
                format!("Script da pasta \"{caminho}\": {} de {} linhas convertidas; o resto ficou comentado no Runner; o original está na aba Scripts e roda com os scripts ligados.", definir.len(), definir.len() + nao.len())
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
                    let c = crate::modulos::http::runner::converter_script(&codigo);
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
                        format!("Script de {titulo} de \"{onde}\": {} de {} linhas convertidas; o resto ficou comentado no Runner; o original está na aba Scripts e roda com os scripts ligados.", validas.len(), validas.len() + nao.len())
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
pub(super) fn sanear_auths(nos: &mut [No], pai: &str, avisos: &mut Vec<String>) {
    for no in nos {
        let caminho = if pai.is_empty() {
            no.name.clone()
        } else {
            format!("{pai} / {}", no.name)
        };
        if let Some(r) = no.request.as_mut() {
            let metodo = r.method.to_uppercase();
            if metodo != "WS"
                && !crate::modulos::http::montagem::METODOS_HTTP.contains(&metodo.as_str())
            {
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
pub(super) fn variaveis_postman(v: &Value) -> Vec<Variavel> {
    v.get("variable")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|x| {
            let chave = x.get("key").and_then(Value::as_str)?;
            Some(Variavel { description: None,
                id: modelo::novo_id(),
                key: chave.into(),
                value: texto_de(x.get("value")),
                // O Postman marca a variável secreta com "type": "secret"
                secret: x.get("type").and_then(|t| t.as_str()) == Some("secret"),
            })
        })
        .collect()
}

// Converte uma coleção do Postman (v2.0/v2.1) num workspace
pub(super) fn de_postman(v: &Value, avisos: &mut Vec<String>) -> Result<No, String> {
    let nome = v
        .pointer("/info/name")
        .and_then(Value::as_str)
        .unwrap_or("Postman");
    let mut w = modelo::novo_workspace(nome);
    // As variáveis da coleção viram o ambiente do workspace
    let variaveis = variaveis_postman(v);
    let ambiente = Ambiente { production: None,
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
            pre_request_script: evento_postman(v, "prerequest"),
            post_response_script: evento_postman(v, "test"),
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
    if json_tem_eventos(v) {
        avisos.push("Os scripts do Postman foram para a aba Scripts das pastas e requisições: ligue os scripts no workspace para eles rodarem.".into());
    }
    Ok(w)
}

// A coleção tem algum script (em qualquer nível)?
fn json_tem_eventos(v: &Value) -> bool {
    v.get("event").and_then(Value::as_array).is_some_and(|e| !e.is_empty())
        || v.get("item").and_then(Value::as_array).is_some_and(|i| i.iter().any(json_tem_eventos))
}

// Os itens (pastas e requisições) do Postman
pub(super) fn itens_postman(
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
                pre_request_script: evento_postman(item, "prerequest"),
                post_response_script: evento_postman(item, "test"),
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
pub(super) fn requisicao_postman(nome: &str, req: &Value, item: &Value) -> No {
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
                    .flat_map(|c| {
                        let p = par_postman(c);
                        let arquivo = c.get("type").and_then(Value::as_str) == Some("file");
                        // O Postman v2.1 guarda vários arquivos num campo: "src": ["/a", "/b"]
                        let caminhos: Vec<String> = match c.get("src") {
                            Some(Value::Array(l)) if arquivo => l
                                .iter()
                                .map(|x| texto_de(Some(x)))
                                .filter(|x| !x.is_empty())
                                .collect(),
                            outro => vec![texto_de(outro)],
                        };
                        let caminhos = if caminhos.is_empty() {
                            vec![String::new()]
                        } else {
                            caminhos
                        };
                        caminhos
                            .into_iter()
                            .map(|caminho| CampoForm {
                                id: modelo::novo_id(),
                                key: p.key.clone(),
                                value: if arquivo {
                                    String::new()
                                } else {
                                    p.value.clone()
                                },
                                enabled: p.enabled,
                                tipo: if arquivo { "file" } else { "text" }.into(),
                                file_info: arquivo.then(|| ArquivoEscolhido {
                                    name: nome_do_arquivo(&caminho),
                                    path: caminho,
                                }),
                            })
                            .collect::<Vec<_>>()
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
                    name: nome_do_arquivo(&caminho),
                    path: caminho,
                });
            }
            _ => r.body_type = "none".into(),
        }
    } else {
        r.body_type = "none".into();
    }
    // Os scripts da requisição vão para a aba Scripts (e ficam guardados como vieram)
    r.pre_request_script = evento_postman(item, "prerequest");
    r.post_response_script = evento_postman(item, "test");
    if let Some(eventos) = item.get("event") {
        r.extra.insert("postmanEvent".into(), eventos.clone());
    }
    no
}

// Um par chave/valor do Postman (disabled → desligado)
pub(super) fn par_postman(v: &Value) -> Par {
    Par {
        id: modelo::novo_id(),
        key: texto_de(v.get("key")),
        value: texto_de(v.get("value")),
        enabled: !v.get("disabled").and_then(Value::as_bool).unwrap_or(false),
    }
}

// A auth do Postman (bearer, basic, apikey, oauth2, noauth)
pub(super) fn auth_postman(v: &Value) -> Auth {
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
pub(super) fn script_postman(v: &Value) -> Option<String> {
    evento_postman(v, "prerequest")
}

// O código de um evento do Postman ("prerequest" ou "test"), se tiver alguma linha
pub(super) fn evento_postman(v: &Value, ouvir: &str) -> Option<String> {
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
// O nome do arquivo de um caminho Unix ou Windows ("C:\\x\\foto.png" → foto.png)
pub(super) fn nome_do_arquivo(caminho: &str) -> String {
    caminho.rsplit(['/', '\\']).next().unwrap_or("").to_string()
}

pub(super) fn texto_de(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(outro) => outro.to_string(),
    }
}
// #endregion
