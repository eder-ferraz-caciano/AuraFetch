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
            .map_err(|e| format!("Falha ao gerar YAML: {e}")),
        Operacao::YamlParaJson => {
            let valor: Value =
                serde_yaml::from_str(entrada).map_err(|e| format!("YAML inválido: {e}"))?;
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
            "JSON inválido na linha {}, coluna {}: {e}",
            e.line(),
            e.column()
        )
    })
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
}
// #endregion
