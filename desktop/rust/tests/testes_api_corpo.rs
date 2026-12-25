//! QA r4: multipart com arquivo na suíte (A1) e o form que codifica o valor depois de trocar
//! a variável (M3: o segredo "a&b=c+d" não quebra o form).

use aura_fetch::modulos::testes_api::{execucao, suite, variaveis::Variaveis};

// #region Testes
// Form: o valor trocado é codificado; multipart: texto, arquivo relativo à suíte e a fronteira
#[test]
fn form_e_multipart() {
    let mut vars = Variaveis::default();
    vars.valores.insert("senha".into(), "a&b=c+d".into());
    let caso: suite::Caso = serde_yaml::from_str(
        "nome: F\npedido:\n  metodo: POST\n  url: http://h/v\n  headers: { Content-Type: application/x-www-form-urlencoded }\n  corpo: usuario=ana&senha={{senha}}\n",
    )
    .unwrap();
    let p = execucao::montar(&caso, &vars, None).unwrap();
    assert_eq!(
        String::from_utf8(p.corpo).unwrap(),
        "usuario=ana&senha=a%26b%3Dc%2Bd"
    );
    // Texto que não é form: o valor vai como está
    let texto: suite::Caso = serde_yaml::from_str(
        "nome: T\npedido: { metodo: POST, url: http://h/v, corpo: \"x {{senha}}\" }\n",
    )
    .unwrap();
    assert_eq!(
        execucao::montar(&texto, &vars, None).unwrap().corpo,
        b"x a&b=c+d"
    );

    let dir = std::env::temp_dir().join(format!("af-corpo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("arq.txt"), "conteúdo do arquivo").unwrap();
    let mp: suite::Caso = serde_yaml::from_str(
        "nome: M\npedido:\n  metodo: POST\n  url: http://h/v\n  multipart:\n    - { nome: usuario, valor: ana }\n    - { nome: senha, valor: \"{{senha}}\" }\n    - { nome: arquivo, arquivo: arq.txt }\n",
    )
    .unwrap();
    let p = execucao::montar(&mp, &vars, Some(&dir)).unwrap();
    let tipo = p
        .headers
        .iter()
        .find(|(k, _)| k == "Content-Type")
        .map(|(_, v)| v.clone())
        .unwrap();
    let fronteira = tipo
        .strip_prefix("multipart/form-data; boundary=")
        .expect(&tipo);
    let corpo = String::from_utf8(p.corpo).unwrap();
    assert!(corpo.contains("name=\"usuario\"\r\n\r\nana\r\n"), "{corpo}");
    assert!(
        corpo.contains("name=\"senha\"\r\n\r\na&b=c+d\r\n"),
        "{corpo}"
    );
    assert!(
        corpo.contains("name=\"arquivo\"; filename=\"arq.txt\"")
            && corpo.contains("conteúdo do arquivo"),
        "{corpo}"
    );
    assert!(corpo.ends_with(&format!("--{fronteira}--\r\n")));
    // Arquivo que não existe: erro com o nome do campo; corpo e multipart juntos: erro
    let falta: suite::Caso = serde_yaml::from_str(
        "nome: X\npedido: { url: http://h, multipart: [ { nome: f, arquivo: nao.txt } ] }\n",
    )
    .unwrap();
    let e = execucao::montar(&falta, &vars, Some(&dir)).unwrap_err();
    assert!(
        e.contains("multipart \"f\"") && e.contains("nao.txt"),
        "{e}"
    );
    let dois: suite::Caso = serde_yaml::from_str(
        "nome: X\npedido: { url: http://h, corpo: a, multipart: [ { nome: f, valor: b } ] }\n",
    )
    .unwrap();
    assert!(
        execucao::montar(&dois, &vars, None)
            .unwrap_err()
            .contains("use um dos dois")
    );
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion

// #region QA r5
// Variável na URL: {{base}} como está; no caminho e na query, o valor codificado
#[test]
fn url_codifica_o_valor() {
    let mut vars = Variaveis::default();
    vars.valores
        .insert("base".into(), "http://127.0.0.1:9/api".into());
    vars.valores.insert("senha".into(), "a&b=c+d #x".into());
    vars.valores.insert("id".into(), "1/2 ?".into());
    let caso: suite::Caso = serde_yaml::from_str(
        "nome: U\npedido: { url: \"{{base}}/itens/{{id}}?s={{senha}}&t=1\" }\n",
    )
    .unwrap();
    let p = execucao::montar(&caso, &vars, None).unwrap();
    assert_eq!(
        p.url,
        "http://127.0.0.1:9/api/itens/1/2%20%3F?s=a%26b%3Dc%2Bd+%23x&t=1"
    );
    let u = url::Url::parse(&p.url).unwrap();
    assert_eq!(
        u.query_pairs().find(|(k, _)| k == "s").unwrap().1,
        "a&b=c+d #x"
    );
    // Host por variável no meio do esquema também fica como está
    vars.valores.insert("host".into(), "127.0.0.1:9".into());
    let c2: suite::Caso =
        serde_yaml::from_str("nome: H\npedido: { url: \"http://{{host}}/x\" }\n").unwrap();
    assert_eq!(
        execucao::montar(&c2, &vars, None).unwrap().url,
        "http://127.0.0.1:9/x"
    );
}
// #endregion

// #region QA r5 (baixos)
// Quebra de linha no nome multipart e corpo+multipart são erros da suíte (rc 2), em português
#[test]
fn erros_da_suite_em_portugues() {
    let e = suite::ler_texto("nome: X\ncasos:\n  - nome: A\n    pedido: { url: http://h, multipart: [ { nome: \"l\\r\\nX-Inj: 1\", valor: a } ] }\n", "x").unwrap_err();
    assert!(e.contains("quebra de linha"), "{e}");
    let e = suite::ler_texto("nome: X\ncasos:\n  - nome: A\n    pedido: { url: http://h, corpo: a, multipart: [ { nome: f, valor: b } ] }\n", "x").unwrap_err();
    assert!(e.contains("use um dos dois"), "{e}");
    let e = aura_fetch::modulos::testes_api::importacao::importar(
        "{\"openapi\": \"3.0.0\", \"paths\": {\"a\": 1 \"b\"}",
    )
    .unwrap_err();
    assert!(
        !e.contains("did not find") && !e.contains("expected"),
        "{e}"
    );
    // O Virar teste copia uma suíte inteira, que abre sem erro
    let caso: suite::Caso =
        serde_yaml::from_str("nome: Login\npedido: { url: http://h }\n").unwrap();
    let y = aura_fetch::modulos::testes_api::importacao::suite_com_caso(&caso).unwrap();
    let s = suite::ler_texto(&y, "colado").unwrap();
    assert_eq!((s.nome.as_str(), s.casos.len()), ("Login", 1));
}
// #endregion
