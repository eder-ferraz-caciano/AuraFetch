//! JSON e YAML: converter de um para o outro, formatar e minificar JSON, mantendo a ordem
//! das chaves como veio.

use serde_json::Value;

// #region Tipos
/// As operações, na ordem do combo da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operacao {
    JsonParaYaml,
    YamlParaJson,
    FormatarJson,
    MinificarJson,
}

pub const OPERACOES: [(&str, Operacao); 4] = [
    ("JSON → YAML", Operacao::JsonParaYaml),
    ("YAML → JSON", Operacao::YamlParaJson),
    ("Formatar JSON", Operacao::FormatarJson),
    ("Minificar JSON", Operacao::MinificarJson),
];
// #endregion

// #region Conversão
// Aplica a operação ao texto de entrada
pub fn converter(entrada: &str, operacao: Operacao) -> Result<String, String> {
    if entrada.trim().is_empty() {
        return Ok(String::new());
    }
    match operacao {
        Operacao::JsonParaYaml => serde_yaml::to_string(&ler_json(entrada)?)
            .map(|yaml| aspas_yaml11(&yaml))
            .map_err(|e| format!("Falha ao gerar YAML: {e}")),
        Operacao::YamlParaJson => {
            let valor: Value = serde_yaml::from_str(entrada).map_err(|e| {
                let onde = e
                    .location()
                    .map(|l| format!(" na linha {}, coluna {}", l.line(), l.column()))
                    .unwrap_or_default();
                format!("YAML inválido{onde}: {}", traduzir(&e.to_string()))
            })?;
            serde_json::to_string_pretty(&valor).map_err(|e| e.to_string())
        }
        Operacao::FormatarJson => {
            serde_json::to_string_pretty(&ler_json(entrada)?).map_err(|e| e.to_string())
        }
        Operacao::MinificarJson => {
            serde_json::to_string(&ler_json(entrada)?).map_err(|e| e.to_string())
        }
    }
}

// Lê o JSON com a linha e a coluna do erro
fn ler_json(entrada: &str) -> Result<Value, String> {
    serde_json::from_str(entrada).map_err(|e| {
        format!(
            "JSON inválido na linha {}, coluna {}: {}",
            e.line(),
            e.column(),
            traduzir(&e.to_string())
        )
    })
}

// O motivo do erro do leitor (em inglês) em português, sem o "at line X column Y" repetido
fn traduzir(erro: &str) -> String {
    let motivo = erro.split(" at line ").next().unwrap_or(erro).trim();
    const TRADUCOES: [(&str, &str); 14] = [
        ("EOF while parsing", "o texto acabou antes de fechar"),
        ("expected value", "esperava um valor"),
        ("expected `,` or `}`", "esperava \",\" ou \"}\""),
        ("expected `,` or `]`", "esperava \",\" ou \"]\""),
        ("expected `:`", "esperava \":\""),
        ("key must be a string", "a chave precisa estar entre aspas"),
        ("trailing comma", "vírgula sobrando no fim"),
        ("trailing characters", "sobrou texto depois do fim"),
        ("invalid escape", "escape inválido na string"),
        (
            "control character",
            "caractere de controle dentro da string",
        ),
        ("invalid number", "número inválido"),
        (
            "did not find expected",
            "estrutura incompleta (faltou fechar algo)",
        ),
        (
            "mapping values are not allowed",
            "\":\" num lugar onde não cabe (falta indentação ou aspas?)",
        ),
        (
            "found character that cannot start any token",
            "caractere que não pode começar um valor (tab na indentação?)",
        ),
    ];
    TRADUCOES
        .iter()
        .find(|(ingles, _)| motivo.contains(ingles))
        .map_or_else(|| motivo.to_string(), |(_, pt)| pt.to_string())
}

// Põe aspas em on/off/yes/no/y/n soltos: leitores YAML 1.1 os leriam como booleanos
fn aspas_yaml11(yaml: &str) -> String {
    const PALAVRAS: [&str; 6] = ["on", "off", "yes", "no", "y", "n"];
    let e_palavra = |t: &str| PALAVRAS.iter().any(|p| p.eq_ignore_ascii_case(t));
    let mut saida = String::new();
    for linha in yaml.lines() {
        let recuo = linha.len() - linha.trim_start().len();
        let (prefixo, resto) = linha.split_at(recuo);
        let (prefixo, resto) = match resto.strip_prefix("- ") {
            Some(r) => (format!("{prefixo}- "), r),
            None => (prefixo.to_string(), resto),
        };
        let nova = match resto.split_once(": ") {
            Some((chave, valor)) => {
                let chave = if e_palavra(chave) {
                    format!("'{chave}'")
                } else {
                    chave.to_string()
                };
                let valor = if e_palavra(valor) {
                    format!("'{valor}'")
                } else {
                    valor.to_string()
                };
                format!("{prefixo}{chave}: {valor}")
            }
            None if resto.ends_with(':') && e_palavra(&resto[..resto.len() - 1]) => {
                format!("{prefixo}'{}':", &resto[..resto.len() - 1])
            }
            None if e_palavra(resto) => format!("{prefixo}'{resto}'"),
            None => format!("{prefixo}{resto}"),
        };
        saida.push_str(&nova);
        saida.push('\n');
    }
    saida
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn converte_mantendo_a_ordem() {
        let yaml = converter(r#"{"z":1,"a":[true,"x"]}"#, Operacao::JsonParaYaml).unwrap();
        assert_eq!(yaml, "z: 1\na:\n- true\n- x\n");
        let json = converter(&yaml, Operacao::YamlParaJson).unwrap();
        assert_eq!(
            converter(&json, Operacao::MinificarJson).unwrap(),
            r#"{"z":1,"a":[true,"x"]}"#
        );
    }

    #[test]
    fn aponta_o_erro() {
        let erro = converter("{\n  \"a\": ,\n}", Operacao::FormatarJson).unwrap_err();
        assert!(erro.contains("linha 2"), "{erro}");
        assert!(converter("a: [", Operacao::YamlParaJson).is_err());
    }

    #[test]
    fn aspas_e_erros_em_portugues() {
        let yaml = converter(
            r#"{"on": "no", "lista": ["yes", "talvez"], "ok": true}"#,
            Operacao::JsonParaYaml,
        )
        .unwrap();
        assert!(yaml.contains("'on': 'no'"), "{yaml}");
        assert!(yaml.contains("- 'yes'"), "{yaml}");
        assert!(yaml.contains("ok: true"), "{yaml}");
        let erro = converter("{\"a\": }", Operacao::FormatarJson).unwrap_err();
        assert!(erro.contains("esperava um valor"), "{erro}");
    }
}
// #endregion
