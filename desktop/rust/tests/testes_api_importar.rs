//! QA r3 (M1–M3): o Importar não grava segredo literal, o Insomnia v4 vira suíte, o Postman traz
//! o bloco variable e o OpenAPI traz os parâmetros; o que falta preencher é dito com nome.

use aura_fetch::modulos::testes_api::{importacao, suite};

// #region Auxiliares
// Importa um arquivo de tests/dados e devolve o YAML gravado e os avisos
fn importar(arquivo: &str) -> (suite::Suite, String, Vec<String>) {
    let texto = std::fs::read_to_string(format!(
        "{}/tests/dados/{arquivo}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let (s, avisos) = importacao::importar(&texto).unwrap_or_else(|e| panic!("{arquivo}: {e}"));
    let yaml = suite::escrever(&s).unwrap();
    // O que se grava volta a ser uma suíte válida
    suite::ler_texto(&yaml, arquivo).unwrap_or_else(|e| panic!("{arquivo}: {e}\n{yaml}"));
    (s, yaml, avisos)
}
// #endregion

// #region Testes
// Nenhum segredo literal (header, query, corpo, Basic do curl) vai para a suíte
#[test]
fn importar_nao_grava_segredo() {
    for (arquivo, segredos) in [
        (
            "postman.json",
            vec!["PMKEY-123", "PMSENHA-456", "PMTOK-789", "PMBEARER-000"],
        ),
        ("curl.txt", vec!["CURLKEY-1", "CURLSENHA-2", "dTpDVVJMUFc="]),
        ("insomnia.json", vec!["INSPW-1", "INSTOK-2", "INSSENHA-3"]),
        ("ins2.json", vec!["INSPW-1", "INSTOK-2", "X-1"]),
    ] {
        let (_, yaml, avisos) = importar(arquivo);
        for s in segredos {
            assert!(!yaml.contains(s), "{arquivo}: {s} literal:\n{yaml}");
        }
        assert!(
            avisos.iter().any(|a| a.contains("Segredos trocados")),
            "{arquivo}: {avisos:?}"
        );
    }
}

// Insomnia v4 (form e JSON), Postman com variable e corpo JSON, OpenAPI com query e caminho
#[test]
fn importados_rodam_ou_dizem_o_que_falta() {
    let (ins, yaml, _) = importar("insomnia.json");
    assert_eq!(ins.casos.len(), 1);
    assert!(yaml.contains("usuario=ana"), "{yaml}");
    let (pm, yaml, avisos) = importar("postman.json");
    assert_eq!(
        pm.variaveis.get("base").map(String::as_str),
        Some("http://127.0.0.1:8791")
    );
    assert!(
        yaml.contains("usuario: ana"),
        "o raw JSON vira JSON: {yaml}"
    );
    let falta = avisos
        .iter()
        .find(|a| a.contains("Falta preencher"))
        .expect("diz o que falta");
    assert!(!falta.contains("base"), "{falta}");
    assert!(
        falta.contains("token") && falta.contains("chaveiro"),
        "{falta}"
    );
    let (api, yaml, avisos) = importar("openapi.json");
    assert!(
        yaml.contains("s: '{{s}}'") || yaml.contains("s: \"{{s}}\""),
        "query s: {yaml}"
    );
    let falta = avisos
        .iter()
        .find(|a| a.contains("Falta preencher"))
        .expect("diz o que falta");
    assert!(falta.contains("id") && falta.contains(" s"), "{falta}");
    assert_eq!(api.descricao, *falta, "o que falta vai também na suíte");
    let inv = importacao::importar(r#"{"_type":"export","__export_format":3,"resources":[]}"#)
        .unwrap_err();
    assert!(inv.contains("formato 3") && inv.contains("v4"), "{inv}");
}
// #endregion

// #region QA r4
// Variáveis secretas do Postman e do ambiente do Insomnia saem da suíte; a senha do form não
// reaproveita o {{senha}} do ambiente; o header do OpenAPI entra no caso
#[test]
fn variaveis_secretas_e_header_do_openapi() {
    let (pm, yaml, avisos) = importar("postman_vars.json");
    for s in ["PMVARTOK-1", "PMVARSENHA-2"] {
        assert!(!yaml.contains(s), "{s} literal:\n{yaml}");
    }
    assert_eq!(
        pm.variaveis.get("base").map(String::as_str),
        Some("http://127.0.0.1:8791")
    );
    let falta = avisos
        .iter()
        .find(|a| a.contains("Falta preencher"))
        .unwrap();
    assert!(falta.contains("apiToken"), "{falta}");
    let (ins, yaml, avisos) = importar("insomnia_env.json");
    assert!(
        !yaml.contains("INSENV-6") && !yaml.contains("INSSENHA-3"),
        "{yaml}"
    );
    let corpo = ins
        .casos
        .iter()
        .find_map(|c| c.pedido.corpo.as_ref())
        .unwrap()
        .to_string();
    assert!(
        corpo.contains("senha={{senha_2}}"),
        "o form não usa o {{senha}} do ambiente: {corpo}"
    );
    let falta = avisos
        .iter()
        .find(|a| a.contains("Falta preencher"))
        .unwrap();
    assert!(falta.contains("senha_2"), "{falta}");
    let (_, yaml, _) = importar("openapi_header.json");
    assert!(
        yaml.contains("X-Token"),
        "o header do OpenAPI entra: {yaml}"
    );
    assert!(
        !yaml.contains("OAHDR-2") && !yaml.contains("OAKEY-1"),
        "{yaml}"
    );
}
// #endregion
