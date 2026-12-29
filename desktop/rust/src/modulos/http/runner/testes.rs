use super::*;

// "espera status 200" (sem =) diz o que falta e mostra a linha certa
#[test]
fn assercao_sem_operador_mostra_a_correcao() {
    let erros = analisar("passo Login\n  espera status 200").unwrap_err();
    assert!(
        erros
            .iter()
            .any(|e| e.contains("falta o operador") && e.contains("espera status = 200")),
        "{erros:?}"
    );
}

#[test]
fn le_o_texto_e_aponta_erros() {
    let plano = analisar("repetir 3\nintervalo 1,5s\ncontinuar\ndefinir u = admin -> global\n\npasso Login\n  token = json $.token\n  espera status = 200\n  espera json data.items[0].id = 7\n  espera tempo < 800ms\n  espera header Content-Type contém json").unwrap();
    assert_eq!(plano.repetir, 3);
    assert_eq!(plano.intervalo, Duration::from_millis(1500));
    assert!(!plano.parar_na_falha);
    assert_eq!(plano.definicoes[0].escopo, Escopo::Global);
    let p = &plano.passos[0];
    assert_eq!(
        p.extracoes[0],
        Extracao {
            variavel: "token".into(),
            origem: Origem::Json("$.token".into()),
            escopo: Escopo::Ambiente
        }
    );
    assert_eq!(p.assercoes.len(), 4);
    let erros = analisar("espera status = 200\npasso\npasso X\n  espera tempo = 3\n  x = json\n  y = foo -> lugar\nrepetir 0\nbla").unwrap_err();
    assert_eq!(erros.len(), 7, "{erros:?}");
    assert!(erros[0].starts_with("Linha 1: a asserção precisa vir dentro de um passo"));
    assert!(analisar("").unwrap_err()[0].contains("não tem passos"));
}

#[test]
fn caminho_json() {
    let v: Value = serde_json::json!({"data": {"items": [{"id": 7, "nome": "a b"}]}, "token": "t"});
    assert_eq!(no_caminho(&v, "$.token"), Some(&serde_json::json!("t")));
    assert_eq!(
        no_caminho(&v, "data.items[0].id"),
        Some(&serde_json::json!(7))
    );
    assert_eq!(
        no_caminho(&v, "$['data']['items'][0]['nome']"),
        Some(&serde_json::json!("a b"))
    );
    assert_eq!(no_caminho(&v, "data.items[3]"), None);
    assert!(partes("a[0").is_err());
}

#[test]
fn converte_scripts_simples() {
    let c = converter_script(
        "pm.test(\"ok\", function () {\n    pm.expect(pm.response.code).to.equal(200);\n});\nconst d = pm.response.json();\npm.environment.set(\"token\", d.token);\npm.globals.set('id', pm.response.json().data.items[0].id);\npm.environment.set(\"fixo\", \"abc\");\npm.response.to.have.status(201);\npm.expect(pm.response.json().nome).to.include('Ana');\npm.expect(pm.response.responseTime).to.be.below(500);\nconsole.log(pm.response.text());\nif (x) { postman.setNextRequest(null) }",
    );
    assert_eq!(
        c.linhas,
        [
            "espera status = 200",
            "token = json $.token -> ambiente",
            "id = json $.data.items[0].id -> global",
            "definir fixo = \"abc\" -> ambiente",
            "espera status = 201",
            "espera json $.nome contém \"Ana\"",
            "espera tempo < 500ms",
        ]
    );
    assert_eq!(c.nao_convertidas.len(), 2);
    // O que converteu volta a ler sem erro
    let texto = format!("passo X\n{}", c.linhas.join("\n"));
    assert!(analisar(&texto).is_ok(), "{:?}", analisar(&texto));
}

#[test]
fn grava_e_compara() {
    let r = Resposta {
        status: 200,
        status_texto: "OK".into(),
        tempo_ms: 30,
        tempo_us: 30_000,
        headers: vec![("Content-Type".into(), "application/json".into())],
        content_type: "application/json".into(),
        corpo: br#"{"n": 7, "s": "Ana Maria", "l": [1, 2]}"#.to_vec(),
        tipo: "json",
        cortado: false,
        cookies: None,
    };
    let j: Value = serde_json::from_slice(&r.corpo).unwrap();
    let caso = |linha: &str| {
        let a = assercao(linha.strip_prefix("espera ").unwrap(), linha).unwrap();
        conferir(&a, &r, Some(&j)).passou
    };
    assert!(caso("espera status = 200"));
    assert!(!caso("espera status != 200"));
    assert!(caso("espera json $.n = 7"));
    assert!(caso("espera json $.s = \"Ana Maria\""));
    assert!(caso("espera json $.s contém maria"));
    assert!(caso("espera json $.l contém 2"));
    assert!(caso("espera json $.n < 8"));
    assert!(!caso("espera json $.x existe"));
    assert!(caso("espera header content-type contém JSON"));
    assert!(caso("espera tempo < 1s"));
    assert!(!caso("espera tempo < 10ms"));
}

#[test]
fn ajustes_da_r14() {
    // existe com null passa (a chave existe); corpo como texto
    let r = Resposta {
        status: 200,
        status_texto: "OK".into(),
        tempo_ms: 1,
        tempo_us: 1_000,
        headers: vec![],
        content_type: "application/json".into(),
        corpo: br#"{"user": {"nulo": null}, "msg": "tudo ok"}"#.to_vec(),
        tipo: "json",
        cortado: false,
        cookies: None,
    };
    let j: Value = serde_json::from_slice(&r.corpo).unwrap();
    let caso = |linha: &str| {
        let a = assercao(linha.strip_prefix("espera ").unwrap(), linha).unwrap();
        conferir(&a, &r, Some(&j)).passou
    };
    assert!(caso("espera json $.user.nulo existe"));
    assert!(!caso("espera json $.user.outro existe"));
    assert!(caso("espera corpo contém tudo ok"));
    // $.. recusado com mensagem; comentário no fim do passo; [n] para nomes repetidos
    let e = analisar("passo A\n  x = json $..token -> ambiente").unwrap_err();
    assert!(
        e[0].contains("descida recursiva ($..) não é suportada"),
        "{e:?}"
    );
    let p = analisar("passo Login   # entra\npasso Login [2]").unwrap();
    assert_eq!(p.passos[0].requisicao, "Login");
    assert_eq!(com_indice(&p.passos[1].requisicao), ("Login", Some(2)));
    // Marcas de direção à mostra no relatório
    assert_eq!(sem_controles("a\u{202E}b"), "a<U+202E>b");
    // pm.response.text() vira corpo
    let c = converter_script("pm.expect(pm.response.text()).to.include(\"ok\");");
    assert_eq!(c.linhas, vec!["espera corpo contém \"ok\"".to_string()]);
}

#[test]
fn nomes_repetidos_tem_referencia_unica() {
    use crate::modulos::http::modelo::{self, Banco};
    let mut pasta = modelo::nova_pasta("Fluxo");
    pasta.children = Some(vec![
        modelo::nova_requisicao("Login"),
        modelo::nova_requisicao("Login"),
        modelo::nova_requisicao("Perfil"),
    ]);
    let id = pasta.id.clone();
    let banco = Banco {
        collection: vec![pasta],
        globals: Vec::new(),
    };
    let nomes = nomes_de_requisicoes(&banco, &id);
    assert_eq!(nomes, vec!["Login [1]", "Login [2]", "Perfil"]);
    // Cada nome do combo acha exatamente uma requisição
    let texto: String = nomes.iter().map(|n| format!("passo {n}\n")).collect();
    let prontos = preparar(&banco, &id, &analisar(&texto).unwrap()).unwrap();
    assert_eq!(prontos.len(), 3);
    assert_ne!(prontos[0].id, prontos[1].id);
    let erro = preparar(&banco, &id, &analisar("passo Login").unwrap()).unwrap_err();
    assert!(
        erro[0].contains("diga qual, como \"Login [2]\""),
        "{erro:?}"
    );
    let erro = preparar(&banco, &id, &analisar("passo Login [3]").unwrap()).unwrap_err();
    assert!(erro[0].contains("[3] não existe"), "{erro:?}");
}

#[test]
fn testes_da_requisicao() {
    let r = Resposta {
        status: 200,
        status_texto: "OK".into(),
        tempo_ms: 5,
        tempo_us: 5_000,
        headers: vec![("Content-Type".into(), "application/json".into())],
        content_type: "application/json".into(),
        corpo: br#"{"token": "t-1"}"#.to_vec(),
        tipo: "json",
        cortado: false,
        cookies: None,
    };
    let mut banco = Banco::default();
    let mut w = modelo::novo_workspace("W");
    let req = modelo::nova_requisicao("R");
    let id = req.id.clone();
    w.children = Some(vec![req]);
    banco.collection.push(w);
    let passo = ler_testes(
        "definir quando = agora -> global\ntoken = json $.token -> global\nespera status = 200\nespera json $.token = t-2",
    )
    .unwrap();
    let antes = definir_antes(&passo, &mut banco, &id);
    assert_eq!(antes[0].valor, "agora");
    let resultado = testar_resposta(&passo, &r, &mut banco, &id);
    assert_eq!(resultado.placar(), (1, 2));
    assert!(
        banco
            .globals
            .iter()
            .any(|v| v.key == "token" && v.value == "t-1")
    );
    let erro = ler_testes("espera status = 200\nrepetir 3").unwrap_err();
    assert!(erro[0].starts_with("Linha 2:"), "{erro:?}");
    let erro = ler_testes("espera status").unwrap_err();
    assert!(erro[0].starts_with("Linha 1:"), "{erro:?}");
    assert_eq!(ler_testes("  ").unwrap(), Passo::default());
}
