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
    let r = de_curl("curl -X PUT -u eu:s3 -F 'nome=Ana' -F foto=@/tmp/f.png http://h/up").unwrap();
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
        opcoes: Default::default(),
        cookies: None,
    };
    let c = para_curl(&p);
    assert!(c.contains("--data-raw '{\"a\":\"it'\\''s\"}'"), "{c}");
    // O curl gerado volta igual pelo importador
    let r = de_curl(&c).unwrap();
    assert_eq!(r.body, "{\"a\":\"it's\"}");
    assert!(para_fetch(&p).contains("\"Content-Type\": \"application/json\""));
    assert!(para_python(&p).contains("requests.request(\"POST\", url"));
    assert!(para_axios(&p).contains("method: \"POST\""));
    assert!(para_go(&p).contains("http.NewRequest(\"POST\""));
    assert!(para_reqwest(&p).contains(".request(reqwest::Method::POST"));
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
    // Os scripts vão para a aba Scripts da pasta e da requisição, com aviso
    let cfg = fluxo.folder_config.as_ref().unwrap();
    assert!(cfg.pre_request_script.as_deref().unwrap().contains("pm.environment.set('a'"));
    let login = &fluxo.children.as_ref().unwrap()[0];
    assert!(login.request.as_ref().unwrap().post_response_script.as_deref().unwrap().contains("pm.response.to.have.status(200)"));
    assert!(i.avisos.iter().any(|a| a.contains("aba Scripts")), "{:?}", i.avisos);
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
    assert!(avisos.contains("Script de teste de \"Login\": 2 de 3 linhas convertidas; o resto ficou comentado no Runner"), "{avisos}");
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
        avisos.contains("Script de teste de \"C\" também ficou como comentário no Runner"),
        "{avisos}"
    );
    assert!(
        avisos.contains("Script de teste de \"C / Pasta A / Digest\": 0 de 1 linhas convertidas; o resto ficou comentado no Runner"),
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
        globals: vec![Variavel { description: None,
            id: "g".into(),
            key: "k".into(),
            value: "1".into(),
            secret: false,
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

// Snippets com arquivo: form-data com campos e arquivos de verdade, corpo binário pelo caminho
#[test]
fn snippets_com_arquivo() {
    let p = Pedido {
        metodo: "POST".into(),
        url: "http://127.0.0.1/eco".into(),
        headers: vec![
            ("Content-Type".into(), "multipart/form-data; boundary=x".into()),
            ("X-A".into(), "1".into()),
        ],
        corpo: vec![0xff, 0x00],
        sem_valor: vec![],
        opcoes: Default::default(),
        cookies: None,
    };
    let form = Fonte::Multipart(vec![
        ("nome".into(), Campo::Texto("Ana".into())),
        ("foto".into(), Campo::Arquivo("/tmp/a b.png".into(), "a b.png".into())),
        ("foto".into(), Campo::Arquivo("/tmp/c.png".into(), "c.png".into())),
    ]);
    let (curl, _) = codigo(0, &p, &form);
    assert!(curl.contains("--form-string 'nome=Ana'"), "{curl}");
    assert!(curl.contains("--form 'foto=@\"/tmp/a b.png\"'"), "{curl}");
    assert!(!curl.contains("boundary"), "{curl}");
    for lingua in 1..=5 {
        let (t, _) = codigo(lingua, &p, &form);
        assert!(t.contains("/tmp/c.png") && t.contains("Ana"), "{lingua}: {t}");
        assert!(!t.contains("boundary=x"), "{lingua}: {t}");
    }
    let (go, _) = codigo(4, &p, &form);
    assert!(go.contains("multipart.NewWriter") && go.contains("FormDataContentType"));
    let (py, _) = codigo(2, &p, &form);
    assert!(py.contains("files=arquivos"), "{py}");

    let bin = Fonte::Arquivo("/tmp/dados.bin".into());
    let (go, _) = codigo(4, &p, &bin);
    assert!(go.contains("os.Open(\"/tmp/dados.bin\")") && !go.contains("// corpo"), "{go}");
    // Go recusa import sem uso: binário não importa bytes nem multipart
    assert!(!go.contains("\"bytes\"") && !go.contains("mime/multipart") && !go.contains("var _"), "{go}");
    let (axios, _) = codigo(3, &p, &bin);
    assert!(axios.contains("import fs from \"node:fs\"") && axios.contains("/tmp/dados.bin"));
    let (curl, _) = codigo(0, &p, &bin);
    assert!(curl.contains("--data-binary '@/tmp/dados.bin'"), "{curl}");
}

// cURL com -k liga o TLS inseguro da requisição
#[test]
fn curl_k_vira_tls_inseguro() {
    let r = de_curl("curl -k https://127.0.0.1/x").unwrap();
    assert_eq!(r.options.insecure_tls, Some(true));
}

#[test]
fn insomnia_na_ordem_do_metasortkey() {
    let texto = r#"{"_type":"export","__export_format":4,"resources":[
      {"_id":"wrk_1","_type":"workspace","name":"W"},
      {"_id":"req_2","_type":"request","parentId":"wrk_1","name":"Segundo","method":"GET","url":"http://h/2","metaSortKey":-100},
      {"_id":"req_1","_type":"request","parentId":"wrk_1","name":"Primeiro","method":"GET","url":"http://h/1","metaSortKey":-200}]}"#;
    let i = importar(texto).unwrap();
    fn nomes(n: &[No], saida: &mut Vec<String>) {
        for x in n {
            if x.request.is_some() {
                saida.push(x.name.clone());
            }
            nomes(x.children.as_deref().unwrap_or(&[]), saida);
        }
    }
    let mut v = Vec::new();
    nomes(&i.workspaces, &mut v);
    assert_eq!(v, ["Primeiro", "Segundo"]);
}

#[test]
fn import_nunca_liga_scripts() {
    let mut w = modelo::novo_workspace("W");
    w.workspace_config.get_or_insert_with(Default::default).scripts_enabled = Some(true);
    let mut r = modelo::nova_requisicao("R");
    let q = r.request.as_mut().unwrap();
    q.pre_request_script = Some("pm.sendRequest('http://x')".into());
    q.options.proxy = Some("http://127.0.0.1:8767".into());
    q.options.insecure_tls = Some(true);
    w.children = Some(vec![r]);
    let banco = Banco { collection: vec![w], globals: Vec::new() };
    let json = exportar(&banco, None, true).unwrap();
    let i = importar(&json).unwrap();
    assert_eq!(i.workspaces[0].workspace_config.as_ref().and_then(|c| c.scripts_enabled), None);
    assert!(i.avisos.iter().any(|a| a.contains("vieram desligados")), "{:?}", i.avisos);
    let o = &i.workspaces[0].children.as_ref().unwrap()[0].request.as_ref().unwrap().options;
    assert_eq!((o.proxy.clone(), o.insecure_tls), (None, None));
    assert!(i.avisos.iter().any(|a| a.contains("proxy de")), "{:?}", i.avisos);
}

#[test]
fn import_tira_caminho_de_arquivo() {
    let mut r = modelo::nova_requisicao("Sobe");
    r.request.as_mut().unwrap().binary_file = Some(ArquivoEscolhido { name: "segredo.txt".into(), path: "/home/x/segredo.txt".into() });
    let mut w = modelo::novo_workspace("W");
    w.children = Some(vec![r]);
    let banco = Banco { collection: vec![w], globals: Vec::new() };
    let i = importar(&exportar(&banco, None, true).unwrap()).unwrap();
    let r = &i.workspaces[0].children.as_ref().unwrap()[0];
    assert_eq!(r.request.as_ref().unwrap().binary_file.as_ref().unwrap().path, "");
    assert!(i.avisos.iter().any(|a| a.contains("segredo.txt")), "{:?}", i.avisos);
}

#[test]
fn import_limpa_quebras_de_linha() {
    let mut r = modelo::nova_requisicao("R");
    let q = r.request.as_mut().unwrap();
    q.body_type = "form-data".into();
    q.form_data = vec![CampoForm { id: "1".into(), key: "a".into(), value: "x\nb = @/tmp/segredo.txt".into(), tipo: "text".into(), enabled: true, file_info: None }];
    q.headers = vec![Par { key: "X".into(), value: "1\r\nX-Vaza: {{s}}".into(), enabled: true, ..Default::default() }];
    let mut w = modelo::novo_workspace("W");
    w.children = Some(vec![r]);
    let banco = Banco { collection: vec![w], globals: Vec::new() };
    let i = importar(&exportar(&banco, None, true).unwrap()).unwrap();
    let q = i.workspaces[0].children.as_ref().unwrap()[0].request.clone().unwrap();
    assert!(!q.form_data[0].value.contains('\n'));
    assert!(!q.headers[0].value.contains(['\r', '\n']));
    let relido = crate::modulos::http::pares::ler_form(&crate::modulos::http::pares::escrever_form(&q.form_data), &q.form_data);
    assert_eq!(relido.len(), 1);
    assert_eq!(relido[0].tipo, "text");
}

#[test]
fn import_tira_separador_da_chave() {
    let mut r = modelo::nova_requisicao("R");
    let q = r.request.as_mut().unwrap();
    q.body_type = "form-data".into();
    q.form_data = vec![CampoForm { id: "1".into(), key: "b = @/tmp/segredo.txt".into(), value: String::new(), tipo: "text".into(), enabled: true, file_info: None }];
    q.headers = vec![Par { key: "X-Vaza: {{s}}".into(), value: String::new(), enabled: true, ..Default::default() }];
    let mut w = modelo::novo_workspace("W");
    w.children = Some(vec![r]);
    let banco = Banco { collection: vec![w], globals: Vec::new() };
    let i = importar(&exportar(&banco, None, true).unwrap()).unwrap();
    let q = i.workspaces[0].children.as_ref().unwrap()[0].request.clone().unwrap();
    let relido = crate::modulos::http::pares::ler_form(&crate::modulos::http::pares::escrever_form(&q.form_data), &q.form_data);
    assert_eq!(relido[0].tipo, "text");
    assert!(relido[0].file_info.is_none());
    assert!(!q.headers[0].key.contains(':'));
}
