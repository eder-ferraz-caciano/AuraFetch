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
        // O Value do serde_json (arbitrary_precision) guarda o texto de cada número
        Operacao::JsonParaYaml => {
            let mut yaml = String::new();
            escrever_yaml(&ler_json(entrada)?, 0, &mut yaml);
            Ok(yaml)
        }
        Operacao::YamlParaJson => {
            let protegido = proteger_numeros_yaml(entrada);
            let mut valor: Value = serde_yaml::from_str(&protegido).map_err(|e| {
                let onde = e
                    .location()
                    .map(|l| format!(" na linha {}, coluna {}", l.line(), l.column().max(1)))
                    .unwrap_or_default();
                format!("YAML inválido{onde}: {}", traduzir(&e.to_string()))
            })?;
            restaurar_numeros(&mut valor);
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

// Chaves repetidas nos mapas em fluxo ({a: 1, b: {c: 2}}) de um trecho, fora de aspas
fn chaves_repetidas_fluxo(trecho: &str, repetidas: &mut Vec<String>) {
    // (é mapa, chaves vistas, texto da chave atual, ainda na chave)
    let mut pilha: Vec<(bool, std::collections::HashSet<String>, String, bool)> = Vec::new();
    let mut aspas: Option<char> = None;
    // Depois de "chave" entre aspas o ":" vale mesmo colado no valor ({"a":1})
    let mut fechou_aspas = false;
    let mut letras = trecho.chars().peekable();
    while let Some(c) = letras.next() {
        let depois_de_aspas = std::mem::take(&mut fechou_aspas);
        if let Some(q) = aspas {
            if c == q {
                aspas = None;
                fechou_aspas = true;
            } else if let Some(topo) = pilha.last_mut().filter(|t| t.3) {
                topo.2.push(c);
            }
            continue;
        }
        match c {
            '"' | '\'' => aspas = Some(c),
            '{' | '[' => pilha.push((c == '{', Default::default(), String::new(), c == '{')),
            '}' | ']' => {
                pilha.pop();
            }
            ',' => {
                if let Some(topo) = pilha.last_mut().filter(|t| t.0) {
                    topo.2.clear();
                    topo.3 = true;
                }
            }
            ':' if depois_de_aspas || letras.peek().is_none_or(|p| [' ', ',', '}'].contains(p)) => {
                if let Some(topo) = pilha.last_mut().filter(|t| t.0 && t.3) {
                    let chave = topo.2.trim().to_string();
                    topo.3 = false;
                    if !topo.1.insert(chave.clone()) && !repetidas.contains(&chave) {
                        repetidas.push(chave);
                    }
                }
            }
            '#' if aspas.is_none() => break,
            _ => {
                if let Some(topo) = pilha.last_mut().filter(|t| t.3) {
                    topo.2.push(c);
                }
            }
        }
    }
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
        if let Some(i) = linha.find('{') {
            chaves_repetidas_fluxo(&linha[i..], &mut repetidas);
        }
        if mapas.last().is_none_or(|(r, _)| *r != recuo) {
            mapas.push((recuo, Default::default()));
        }
        let (_, vistas) = mapas.last_mut().expect("mapa");
        if !vistas.insert(chave.clone()) && !repetidas.contains(&chave) {
            repetidas.push(chave);
        }
    }
    for linha in entrada.lines() {
        // Mapas em fluxo numa linha sem "chave:" (ex.: "- {a: 1, a: 2}" ou só "{a: 1, a: 2}")
        let conteudo = linha.trim_start().trim_start_matches("- ");
        if conteudo.starts_with(['{', '[']) {
            chaves_repetidas_fluxo(conteudo, &mut repetidas);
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
            e.column().max(1),
            traduzir(&e.to_string())
        )
    })
}

// O motivo do erro do leitor (em inglês) em português, sem o "at line X column Y" repetido
fn traduzir(erro: &str) -> String {
    let motivo = erro.split(" at line ").next().unwrap_or(erro).trim();
    const TRADUCOES: &[(&str, &str)] = &[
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
        (
            "recursion limit exceeded",
            "aninhamento fundo demais (mais de 128 níveis de [ ou {)",
        ),
    ];
    TRADUCOES
        .iter()
        .find(|(ingles, _)| motivo.contains(ingles))
        .map_or_else(|| motivo.to_string(), |(_, pt)| pt.to_string())
}

// #endregion

// #region YAML a partir do JSON
// Escreve o valor em YAML de blocos (como o serde_yaml), mas com os números no texto original
fn escrever_yaml(valor: &Value, recuo: usize, saida: &mut String) {
    let margem = " ".repeat(recuo);
    match valor {
        Value::Object(mapa) if !mapa.is_empty() => {
            for (chave, item) in mapa {
                saida.push_str(&format!("{margem}{}:", escalar_texto(chave)));
                escrever_filho(item, recuo, saida);
            }
        }
        Value::Array(lista) if !lista.is_empty() => {
            for item in lista {
                saida.push_str(&format!("{margem}-"));
                match item {
                    // Mapa dentro de lista: a primeira chave na linha do traço
                    Value::Object(mapa) if !mapa.is_empty() => {
                        let mut dentro = String::new();
                        escrever_yaml(item, recuo + 2, &mut dentro);
                        saida.push(' ');
                        saida.push_str(dentro.trim_start());
                    }
                    _ => escrever_filho(item, recuo, saida),
                }
            }
        }
        outro => {
            saida.push_str(&margem);
            saida.push_str(&escalar(outro));
            saida.push('\n');
        }
    }
}

// O que vem depois de "chave:" ou "-": escalar na mesma linha, estrutura nas linhas de baixo
fn escrever_filho(item: &Value, recuo: usize, saida: &mut String) {
    match item {
        Value::Object(m) if !m.is_empty() => {
            saida.push('\n');
            escrever_yaml(item, recuo + 2, saida);
        }
        // Lista sob uma chave fica no mesmo recuo da chave (o estilo do serde_yaml)
        Value::Array(l) if !l.is_empty() => {
            saida.push('\n');
            escrever_yaml(item, recuo, saida);
        }
        _ => {
            saida.push(' ');
            saida.push_str(&escalar(item));
            saida.push('\n');
        }
    }
}

// Um valor sem filhos em YAML
fn escalar(valor: &Value) -> String {
    match valor {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => escalar_texto(s),
        Value::Object(_) => "{}".into(),
        Value::Array(_) => "[]".into(),
    }
}

// Uma string em YAML: sem aspas quando dá, entre '' quando ela seria lida como outra coisa
// (on/no/yes viram booleanos em YAML 1.1, "12" vira número), entre "" com escapes se precisar
fn escalar_texto(texto: &str) -> String {
    const PALAVRAS: [&str; 11] = [
        "on", "off", "yes", "no", "y", "n", "true", "false", "null", "~", "",
    ];
    let especial_no_inicio = texto.starts_with([
        '-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%', '@',
        '`', ' ',
    ]);
    let precisa_escape = texto.chars().any(|c| c.is_control()) || texto.contains('\\');
    let parece_outra_coisa = PALAVRAS.iter().any(|p| p.eq_ignore_ascii_case(texto))
        || texto.parse::<f64>().is_ok()
        || texto.starts_with("0x")
        || especial_no_inicio
        || texto.ends_with(' ')
        || texto.contains(": ")
        || texto.contains(" #")
        || texto.ends_with(':');
    if precisa_escape {
        serde_json::to_string(texto).unwrap_or_default()
    } else if parece_outra_coisa {
        format!("'{}'", texto.replace('\'', "''"))
    } else {
        texto.to_string()
    }
}
// #endregion

// #region Números do YAML
/// Marca de um número protegido: o leitor de YAML não aguenta inteiros além de u64 e troca
/// 1.0e2 por 100.0; o número passa como string marcada e volta como número no JSON.
const MARCA: &str = "\u{E000}num:";

// Põe aspas com a marca nos números soltos do YAML de blocos ("chave: 123", "- 1.5e3")
fn proteger_numeros_yaml(yaml: &str) -> String {
    let e_numero = |t: &str| {
        let t = t.strip_prefix(['-', '+']).unwrap_or(t);
        let (mantissa, expoente) = t.split_once(['e', 'E']).unwrap_or((t, "0"));
        let expoente = expoente.strip_prefix(['-', '+']).unwrap_or(expoente);
        let (inteira, fracao) = mantissa.split_once('.').unwrap_or((mantissa, "0"));
        !inteira.is_empty()
            && [inteira, fracao, expoente]
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    };
    let mut saida = String::with_capacity(yaml.len() + 64);
    for linha in yaml.lines() {
        let (corpo, comentario) = match linha.find(" #") {
            Some(i) => linha.split_at(i),
            None => (linha, ""),
        };
        let valor_inicio = corpo.rfind(": ").map(|i| i + 2).or_else(|| {
            let recuo = corpo.len() - corpo.trim_start().len();
            corpo[recuo..].starts_with("- ").then_some(recuo + 2)
        });
        match valor_inicio {
            Some(i) if e_numero(corpo[i..].trim()) => {
                saida.push_str(&corpo[..i]);
                saida.push_str(&format!("\"{MARCA}{}\"", corpo[i..].trim()));
                saida.push_str(comentario);
            }
            _ => saida.push_str(linha),
        }
        saida.push('\n');
    }
    saida
}

// Troca as strings marcadas pelos números com o texto original
fn restaurar_numeros(valor: &mut Value) {
    match valor {
        Value::String(s) if s.starts_with(MARCA) => {
            let texto = &s[MARCA.len()..];
            // O JSON não aceita "+" no começo nem ".5": arruma só o que precisa
            let texto = texto.strip_prefix('+').unwrap_or(texto);
            if let Ok(numero) = texto.parse::<serde_json::Number>() {
                *valor = Value::Number(numero);
            } else {
                *valor = Value::String(texto.to_string());
            }
        }
        Value::Array(lista) => lista.iter_mut().for_each(restaurar_numeros),
        Value::Object(mapa) => mapa.values_mut().for_each(restaurar_numeros),
        _ => {}
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aninhamento_fundo_em_portugues() {
        let fundo = format!("{}{}", "[".repeat(300), "]".repeat(300));
        let e = converter(&fundo, Operacao::JsonParaYaml).unwrap_err();
        assert!(
            e.ends_with("aninhamento fundo demais (mais de 128 níveis de [ ou {)"),
            "{e}"
        );
    }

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
        assert_eq!(chaves_repetidas_yaml("{a: 1, a: 2}\n"), ["a"]);
        assert_eq!(chaves_repetidas_yaml("{\"a\":1,\"a\":2}"), ["a"]);
        assert_eq!(chaves_repetidas_yaml("- [1, {b: 2, b: 3}]\n"), ["b"]);
        assert_eq!(
            chaves_repetidas_yaml("x: [{c: 1}, {c: 2, d: {c: 3, c: 4}}]\n"),
            ["c"]
        );
        assert_eq!(
            chaves_repetidas_yaml("x: {b: 1, 'b': 2, c: {d: 1}, e: [1, 2]}\n"),
            ["b"]
        );
        assert!(chaves_repetidas_yaml("x: {a: 1, b: {a: 2}}\n").is_empty());
    }

    #[test]
    fn numeros_grandes_nos_dois_sentidos() {
        // O serde_json escreve 1.0e2 como 1.0e+2: o mesmo número, sem perder precisão
        let yaml = converter(
            r#"{"g": 12345678901234567890123, "e": 1.0e2, "l": [1, {"a": "x"}], "v": {}}"#,
            Operacao::JsonParaYaml,
        )
        .unwrap();
        assert_eq!(
            yaml,
            "g: 12345678901234567890123\ne: 1.0e+2\nl:\n- 1\n- a: x\nv: {}\n"
        );
        let json = converter(
            "n: 12345678901234567890123\ne: 1.0e2\ns: '12'\nl:\n  - 3 # comentário\n",
            Operacao::YamlParaJson,
        )
        .unwrap();
        assert!(json.contains("\"n\": 12345678901234567890123"), "{json}");
        assert!(
            json.contains("\"e\": 1.0e+2") || json.contains("\"e\": 1.0e2"),
            "{json}"
        );
        assert!(json.contains("\"s\": \"12\""), "{json}");
        assert!(json.contains("3"), "{json}");
        // E o YAML gerado volta igual
        let ida = r#"{"a":"on","b":"12","c":"x: y","d":"linha\nnova","e":true,"f":null}"#;
        let volta = converter(
            &converter(ida, Operacao::JsonParaYaml).unwrap(),
            Operacao::YamlParaJson,
        )
        .unwrap();
        assert_eq!(converter(&volta, Operacao::MinificarJson).unwrap(), ida);
    }
}
// #endregion
