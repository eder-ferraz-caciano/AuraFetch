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
        // Valida pelo serde, mas reescreve o texto original: os números saem como foram escritos
        Operacao::FormatarJson => {
            ler_json(entrada)?;
            Ok(reformatar(entrada, true))
        }
        Operacao::MinificarJson => {
            ler_json(entrada)?;
            Ok(reformatar(entrada, false))
        }
    }
}

// Reescreve o JSON (já validado) com recuo de 2 espaços ou sem espaço nenhum, sem tocar no
// texto de números e strings
fn reformatar(entrada: &str, bonito: bool) -> String {
    let mut saida = String::with_capacity(entrada.len());
    let mut nivel = 0usize;
    let mut chars = entrada.chars().peekable();
    let quebra = |saida: &mut String, nivel: usize| {
        saida.push('\n');
        saida.push_str(&"  ".repeat(nivel));
    };
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                saida.push(c);
                while let Some(d) = chars.next() {
                    saida.push(d);
                    match d {
                        '\\' => saida.extend(chars.next()),
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '{' | '[' => {
                saida.push(c);
                while chars.peek().is_some_and(|d| d.is_whitespace()) {
                    chars.next();
                }
                // Vazio fica junto: {} e []
                if matches!(chars.peek(), Some('}') | Some(']')) {
                    saida.extend(chars.next());
                } else {
                    nivel += 1;
                    if bonito {
                        quebra(&mut saida, nivel);
                    }
                }
            }
            '}' | ']' => {
                nivel = nivel.saturating_sub(1);
                if bonito {
                    quebra(&mut saida, nivel);
                }
                saida.push(c);
            }
            ',' => {
                saida.push(c);
                if bonito {
                    quebra(&mut saida, nivel);
                }
            }
            ':' => saida.push_str(if bonito { ": " } else { ":" }),
            c if c.is_whitespace() => {}
            c => saida.push(c),
        }
    }
    saida
}

// As chaves que aparecem mais de uma vez no mesmo objeto (o leitor guarda só a última)
pub fn chaves_repetidas_json(entrada: &str) -> Vec<String> {
    // (é objeto, chaves já vistas, a próxima string é chave)
    let mut pilha: Vec<(bool, std::collections::HashSet<String>, bool)> = Vec::new();
    let mut repetidas = Vec::new();
    let mut chars = entrada.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut texto = String::new();
                while let Some(d) = chars.next() {
                    match d {
                        '\\' => texto.extend(chars.next()),
                        '"' => break,
                        _ => texto.push(d),
                    }
                }
                if let Some((true, vistas, chave @ true)) = pilha.last_mut() {
                    *chave = false;
                    if !vistas.insert(texto.clone()) && !repetidas.contains(&texto) {
                        repetidas.push(texto);
                    }
                }
            }
            '{' => pilha.push((true, Default::default(), true)),
            '[' => pilha.push((false, Default::default(), false)),
            '}' | ']' => {
                pilha.pop();
            }
            ',' => {
                if let Some((true, _, chave)) = pilha.last_mut() {
                    *chave = true;
                }
            }
            _ => {}
        }
    }
    repetidas
}

// O mesmo no YAML de blocos: chave repetida no mesmo recuo e no mesmo mapa
pub fn chaves_repetidas_yaml(entrada: &str) -> Vec<String> {
    // (recuo, chaves do mapa nesse recuo)
    let mut mapas: Vec<(usize, std::collections::HashSet<String>)> = Vec::new();
    let mut repetidas = Vec::new();
    for linha in entrada.lines() {
        let conteudo = linha.trim_start();
        if conteudo.is_empty() || conteudo.starts_with('#') || conteudo.starts_with("---") {
            continue;
        }
        let mut recuo = linha.len() - conteudo.len();
        let mut resto = conteudo;
        // "- chave: valor" abre um mapa novo dentro do item da lista
        let item = resto.starts_with("- ");
        if item {
            resto = resto[2..].trim_start();
            recuo += 2;
        }
        mapas.retain(|(r, _)| *r < recuo || (*r == recuo && !item));
        let Some((chave, _)) = resto.split_once(':').filter(|(c, v)| {
            !c.is_empty()
                && !c.starts_with(['"', '\'', '[', '{'])
                && (v.is_empty() || v.starts_with(' '))
        }) else {
            continue;
        };
        let chave = chave.trim().to_string();
        if mapas.last().is_none_or(|(r, _)| *r != recuo) {
            mapas.push((recuo, Default::default()));
        }
        let (_, vistas) = mapas.last_mut().expect("mapa");
        if !vistas.insert(chave.clone()) && !repetidas.contains(&chave) {
            repetidas.push(chave);
        }
    }
    repetidas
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

    #[test]
    fn numeros_ficam_como_escritos() {
        let grande = r#"{"n": 12345678901234567890123, "e": 1.0e2, "v": [], "o": {}}"#;
        assert_eq!(
            converter(grande, Operacao::MinificarJson).unwrap(),
            r#"{"n":12345678901234567890123,"e":1.0e2,"v":[],"o":{}}"#
        );
        let bonito = converter(r#"{"a":[1,{"b":"x, y: {"}]}"#, Operacao::FormatarJson).unwrap();
        assert_eq!(
            bonito,
            "{\n  \"a\": [\n    1,\n    {\n      \"b\": \"x, y: {\"\n    }\n  ]\n}"
        );
    }

    #[test]
    fn acha_chaves_repetidas() {
        assert_eq!(chaves_repetidas_json(r#"{"a":1,"a":2,"b":{"a":3}}"#), ["a"]);
        assert!(chaves_repetidas_json(r#"[{"a":1},{"a":2}]"#).is_empty());
        assert_eq!(chaves_repetidas_yaml("a: 1\nb:\n  a: 2\na: 3\n"), ["a"]);
        assert!(chaves_repetidas_yaml("- a: 1\n- a: 2\n").is_empty());
    }
}
// #endregion
