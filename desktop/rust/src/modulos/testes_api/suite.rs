//! O formato da suíte (YAML ou JSON) e a leitura dos arquivos: uma suíte por arquivo, uma
//! pasta de suítes por projeto. Só formato de dados: quem roda é `execucao`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

// #region Tipos
/// Uma suíte: os ambientes, as variáveis, o preparo (antes), os casos e a limpeza (depois).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Suite {
    pub nome: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub descricao: String,
    /// Variáveis por ambiente (dev, homolog…). Valor "chaveiro:x" vem do chaveiro do sistema;
    /// "env:X" vem da variável de ambiente X (para CI).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ambientes: BTreeMap<String, BTreeMap<String, String>>,
    /// Variáveis de todos os ambientes (o ambiente vence).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub variaveis: BTreeMap<String, String>,
    /// Casos de preparo (login…): rodam antes; falhou, a suíte não roda.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub antes: Vec<Caso>,
    pub casos: Vec<Caso>,
    /// Casos de limpeza: rodam no fim, mesmo com falha.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub depois: Vec<Caso>,
}

/// Um caso: a requisição, o que se espera dela e o que guardar para os próximos.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Caso {
    pub nome: String,
    pub pedido: Pedido,
    pub espera: Espera,
    /// variável → caminho JSON ($.token), "header:Nome" ou "status".
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub extrair: BTreeMap<String, String>,
    /// Pula o caso (com o motivo no relatório).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pular: Option<String>,
}

/// A requisição do caso (aceita {{variaveis}} em tudo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pedido {
    pub metodo: String,
    pub url: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub query: BTreeMap<String, String>,
    /// Objeto/lista vira JSON (com Content-Type); texto vai como está (com Content-Type
    /// form-urlencoded, o valor de cada {{variavel}} é codificado depois de trocado).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corpo: Option<Value>,
    /// Corpo multipart/form-data: campos de texto (`valor`) e de arquivo (`arquivo`, caminho
    /// absoluto ou relativo à pasta da suíte). Não vai junto com `corpo`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub multipart: Vec<CampoMultipart>,
    /// Prazo da requisição em ms (padrão 30 000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prazo_ms: Option<u64>,
}

impl Default for Pedido {
    // GET sem nada
    fn default() -> Self {
        Self {
            metodo: "GET".into(),
            url: String::new(),
            headers: BTreeMap::new(),
            query: BTreeMap::new(),
            corpo: None,
            multipart: Vec::new(),
            prazo_ms: None,
        }
    }
}

/// Um campo do corpo multipart: texto ou arquivo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampoMultipart {
    pub nome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arquivo: Option<String>,
}

/// O que se espera da resposta (tudo opcional).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Espera {
    /// 200, "2xx", "200-299" ou [200, 201].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tempo_max_ms: Option<u64>,
    /// Header → valor exato, ou { contem / regex / existe }.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, Value>,
    /// O JSON da resposta contém este (objetos em parte, listas e valores iguais).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corpo_parcial: Option<Value>,
    /// O JSON da resposta é exatamente este.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corpo_igual: Option<Value>,
    /// O corpo (texto) contém este pedaço.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corpo_contem: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub json: Vec<RegraJson>,
    /// JSON Schema (o subconjunto comum: type, required, properties, items, enum…).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esquema: Option<Value>,
    /// Compara com o snapshot gravado (o primeiro envio grava; "aceitar" atualiza).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub snapshot: bool,
}

/// Uma regra sobre um caminho JSON: um comparador por regra.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RegraJson {
    pub caminho: String,
    /// `igual: null` vale (confere que o campo é null): presente vira Some, até com null.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub igual: Option<Value>,
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub diferente: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maior: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menor: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contem: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existe: Option<bool>,
    /// string, number, integer, boolean, object, array ou null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
    /// Tamanho de lista, texto ou objeto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tamanho: Option<usize>,
}
// #endregion

// Um campo presente vira Some (até com null); ausente fica None pelo `default`
fn presente<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

// #region Leitura
// Lê uma suíte (YAML; JSON também é YAML) com a mensagem de erro em português
pub fn ler_texto(texto: &str, origem: &str) -> Result<Suite, String> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    if texto.trim().is_empty() {
        return Err(format!(
            "{origem}: o arquivo está vazio (uma suíte precisa de casos)."
        ));
    }
    let texto_original = texto;
    let suite: Suite = serde_yaml::from_str(texto).map_err(|e| {
        let local = e
            .location()
            .map(|l| format!("linha {}, coluna {}: ", l.line(), l.column().max(1)))
            .unwrap_or_default();
        let mut texto = traduzir_erro_yaml(&e.to_string());
        // A posição já vai na frente; o serde_yaml repete a mesma no fim
        if let Some(l) = e.location() {
            texto = texto.replace(&format!(" na linha {} coluna {}", l.line(), l.column()), "");
        }
        // Um [ ou { sem fechar: diz isso (QA r7: "nome: [" dava "tipo errado: veio uma lista")
        if let Some((linha, abre)) = colchete_aberto(texto_original) {
            let fecha = if abre == '[' { ']' } else { '}' };
            return format!(
                "{origem}: linha {linha}: o {abre} não fecha (falta o {fecha}) · {texto}"
            );
        }
        format!("{origem}: {local}{texto}")
    })?;
    validar(&suite).map_err(|(erro, trecho)| {
        // A linha onde o trecho aparece no arquivo (o primeiro lugar)
        let linha = trecho.filter(|t| !t.is_empty()).and_then(|t| {
            texto
                .lines()
                .position(|l| l.contains(t.as_str()))
                .map(|i| format!("linha {}: ", i + 1))
        });
        format!("{origem}: {}{erro}", linha.unwrap_or_default())
    })?;
    Ok(suite)
}

// Lê a suíte de um arquivo
pub fn ler_arquivo(caminho: &Path) -> Result<Suite, String> {
    let texto = std::fs::read_to_string(caminho).map_err(|e| {
        format!(
            "{}: {}",
            caminho.display(),
            crate::compartilhado::arquivo::erro(&e)
        )
    })?;
    let mut suite = ler_texto(&texto, &caminho.display().to_string())?;
    if suite.nome.trim().is_empty() {
        suite.nome = nome_do_arquivo(caminho);
    }
    Ok(suite)
}

// As suítes de uma pasta (*.yaml, *.yml, *.json, sem as pastas de snapshot), em ordem
pub fn arquivos_da_pasta(pasta: &Path) -> Result<Vec<PathBuf>, String> {
    let mut lista = Vec::new();
    juntar_arquivos(pasta, &mut lista, 0)?;
    lista.sort();
    Ok(lista)
}

// Desce as pastas (até 6 níveis) juntando os arquivos de suíte
fn juntar_arquivos(pasta: &Path, lista: &mut Vec<PathBuf>, nivel: usize) -> Result<(), String> {
    let entradas = std::fs::read_dir(pasta).map_err(|e| {
        let motivo = match e.kind() {
            std::io::ErrorKind::NotFound => "a pasta não existe".to_string(),
            _ if pasta.is_file() => "é um arquivo, não uma pasta".to_string(),
            // QA r7: /root/ dizia "sem permissão para acessar o arquivo"
            std::io::ErrorKind::PermissionDenied => "sem permissão para ler a pasta".to_string(),
            _ => crate::compartilhado::arquivo::erro(&e),
        };
        format!(
            "{}: {motivo}",
            crate::compartilhado::texto::caminho(&pasta.display().to_string())
        )
    })?;
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let nome = entrada.file_name().to_string_lossy().to_string();
        if nome.starts_with('.') || nome == super::snapshot::PASTA {
            continue;
        }
        if caminho.is_dir() {
            if nivel < 6 {
                juntar_arquivos(&caminho, lista, nivel + 1)?;
            }
        } else if matches!(
            caminho.extension().and_then(|e| e.to_str()),
            Some("yaml" | "yml" | "json")
        ) {
            lista.push(caminho);
        }
    }
    Ok(())
}

// O nome da suíte a partir do arquivo ("animais.yaml" → "animais")
pub fn nome_do_arquivo(caminho: &Path) -> String {
    caminho
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "suíte".into())
}

// Grava a suíte em YAML
pub fn escrever(suite: &Suite) -> Result<String, String> {
    super::importacao::yaml_limpo(suite)
}
// #endregion

// #region Validação
// Confere o que o serde não confere: nomes, URL e o status esperado
pub fn validar(suite: &Suite) -> Result<(), (String, Option<String>)> {
    if suite.casos.is_empty() {
        return Err((
            "a suíte não tem casos (\"casos:\" vazio ou ausente); antes e depois sozinhos não testam nada.".into(),
            None,
        ));
    }
    let todos = suite.antes.iter().chain(&suite.casos).chain(&suite.depois);
    let mut nomes = std::collections::HashSet::new();
    for (i, caso) in todos.enumerate() {
        let quem = if caso.nome.trim().is_empty() {
            format!("caso {}", i + 1)
        } else {
            format!("caso \"{}\"", caso.nome)
        };
        let sem = |m: String| (m, None);
        let com = |m: String, t: &str| (m, Some(t.to_string()));
        if caso.nome.trim().is_empty() {
            return Err(sem(format!("{quem}: falta o nome.")));
        }
        // Corpo e multipart juntos, ou quebra de linha no nome de uma parte (viraria uma linha
        // de header na parte): erro da suíte, não falha do caso (QA r5)
        if caso.pedido.corpo.is_some() && !caso.pedido.multipart.is_empty() {
            return Err(com(
                format!("{quem}: o pedido tem corpo e multipart; use um dos dois."),
                "multipart",
            ));
        }
        if let Some(c) = caso.pedido.multipart.iter().find(|c| {
            c.nome.contains(['\r', '\n'])
                || c.arquivo
                    .as_deref()
                    .is_some_and(|a| a.contains(['\r', '\n']))
        }) {
            return Err(sem(format!(
                "{quem}: o campo multipart \"{}\" tem quebra de linha no nome ou no arquivo.",
                c.nome.replace(['\r', '\n'], "↵")
            )));
        }
        if !nomes.insert(caso.nome.trim().to_string()) {
            return Err(com(
                format!(
                    "{quem}: nome repetido (cada caso precisa de um nome único, que é o nome do snapshot)."
                ),
                &caso.nome,
            ));
        }
        if caso.pedido.url.trim().is_empty() {
            return Err(com(format!("{quem}: falta a url do pedido."), &caso.nome));
        }
        // Método: um token HTTP (letras, sem espaço), não "FOO BAR"
        let metodo = caso.pedido.metodo.trim();
        if metodo.is_empty()
            || !metodo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+.^_`|~-".contains(c))
        {
            return Err(com(
                format!(
                    "{quem}: método \"{metodo}\" inválido (use GET, POST, PUT, PATCH, DELETE, HEAD ou OPTIONS)."
                ),
                metodo,
            ));
        }
        if let Some(s) = &caso.espera.status {
            super::assercoes::faixa_de_status(s).map_err(|e| sem(format!("{quem}: {e}")))?;
        }
        for regra in &caso.espera.json {
            super::assercoes::comparadores(regra)
                .map_err(|e| com(format!("{quem}: {e}"), &regra.caminho))?;
            crate::modulos::http::runner::validar_caminho(&regra.caminho)
                .map_err(|e| com(format!("{quem}: {e}"), &regra.caminho))?;
        }
        for (nome, de) in &caso.extrair {
            let de = de.trim();
            if de != "status" && !de.starts_with("header:") {
                crate::modulos::http::runner::validar_caminho(de)
                    .map_err(|e| com(format!("{quem}: extrair {nome}: {e}"), de))?;
            }
        }
        if let Some(esquema) = &caso.espera.esquema
            && let Some(ruim) = tipo_de_esquema_invalido(esquema)
        {
            return Err(com(
                format!(
                    "{quem}: esquema com type \"{ruim}\" (aceitos: string, number, integer, boolean, object, array, null)."
                ),
                &ruim,
            ));
        }
    }
    Ok(())
}

// O primeiro "type" do esquema que não é um tipo do JSON Schema (procura em tudo)
fn tipo_de_esquema_invalido(esquema: &Value) -> Option<String> {
    const TIPOS: [&str; 7] = [
        "string", "number", "integer", "boolean", "object", "array", "null",
    ];
    match esquema {
        Value::Object(m) => {
            let ruim = match m.get("type") {
                Some(Value::String(t)) if !TIPOS.contains(&t.as_str()) => Some(t.clone()),
                Some(Value::Array(l)) => l
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|t| !TIPOS.contains(t))
                    .map(String::from),
                _ => None,
            };
            ruim.or_else(|| {
                m.iter()
                    .filter(|(k, _)| {
                        k.as_str() != "type" && k.as_str() != "enum" && k.as_str() != "const"
                    })
                    .find_map(|(_, v)| tipo_de_esquema_invalido(v))
            })
        }
        Value::Array(l) => l.iter().find_map(tipo_de_esquema_invalido),
        _ => None,
    }
}

// O primeiro [ ou { que não fecha (fora de aspas e comentários): (linha, caractere)
fn colchete_aberto(texto: &str) -> Option<(usize, char)> {
    let mut pilha: Vec<(usize, char)> = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let mut aspas: Option<char> = None;
        let mut anterior = ' ';
        for c in linha.chars() {
            match aspas {
                Some(q) if c == q => aspas = None,
                Some(_) => {}
                None => match c {
                    '"' | '\'' => aspas = Some(c),
                    '#' if anterior.is_whitespace() => break,
                    '[' | '{' => pilha.push((n + 1, c)),
                    ']' | '}' => {
                        pilha.pop();
                    }
                    _ => {}
                },
            }
            anterior = c;
        }
    }
    pilha.first().copied()
}

// Erros do serde_yaml em português, nos casos comuns
pub fn traduzir_erro_yaml(erro: &str) -> String {
    // A frase mais longa primeiro: "did not find expected ',' or '}'" antes de "expected"
    // (QA r6: a ordem deixava "faltou uma vírgula or '}'" e "could not find esperava ':'")
    let mut pares: Vec<(&str, &str)> = vec![
        (
            "did not find expected ',' or '}'",
            "faltou uma vírgula ou o } que fecha",
        ),
        (
            "did not find expected ',' or ']'",
            "faltou uma vírgula ou o ] que fecha",
        ),
        (
            "did not find expected '-' indicator",
            "faltou o - do item da lista",
        ),
        ("did not find expected node content", "faltou um valor"),
        (
            "did not find expected key",
            "faltou uma chave (confira a indentação)",
        ),
        ("did not find expected ','", "faltou uma vírgula"),
        ("could not find expected ':'", "faltou o : (nome: valor)"),
        (
            "found character that cannot start any token",
            "caractere que não pode começar um valor (TAB na indentação? use espaços)",
        ),
        (
            "found a tab character that violates indentation",
            "achei um TAB na indentação (use espaços)",
        ),
        (
            "found a tab character",
            "achei um TAB (use espaços na indentação)",
        ),
        ("found unexpected end of stream", "o arquivo acabou no meio"),
        ("found unknown escape character", "escape desconhecido"),
        ("found unexpected ':'", "\":\" fora do lugar"),
        ("unknown anchor", "alias (*nome) sem a âncora (&nome)"),
        ("recursion limit exceeded", "aninhamento fundo demais"),
        ("repetition limit exceeded", "alias repetido demais"),
        (
            "found undefined alias",
            "alias (*nome) sem a âncora (&nome)",
        ),
        ("found duplicate anchor", "âncora (&nome) repetida"),
        (
            "mapping values are not allowed in this context",
            "\":\" fora do lugar (ponha o valor entre aspas)",
        ),
        (
            "block sequence entries are not allowed in this context",
            "item de lista (-) fora do lugar",
        ),
        ("while scanning a simple key", "ao ler uma chave"),
        ("while scanning a quoted scalar", "num texto entre aspas"),
        (
            "while scanning a block scalar",
            "num texto de várias linhas",
        ),
        ("while scanning an anchor", "ao ler uma âncora"),
        ("while scanning an alias", "ao ler um alias"),
        ("while scanning a tag", "ao ler uma tag"),
        (
            "while scanning for the next token",
            "ao ler o próximo valor",
        ),
        ("while parsing a flow mapping", "dentro de um { … }"),
        ("while parsing a flow sequence", "dentro de um [ … ]"),
        ("while parsing a block mapping", "num bloco de campos"),
        ("while parsing a block collection", "numa lista"),
        ("while parsing a flow node", "ao ler um valor"),
        ("while parsing a block node", "ao ler um valor"),
        ("while parsing a node", "ao ler um valor"),
        ("while parsing", "ao ler"),
        (
            "EOF while parsing a value",
            "o arquivo acabou antes de um valor",
        ),
        (
            "EOF while parsing an object",
            "o arquivo acabou dentro de um { … }",
        ),
        (
            "EOF while parsing a list",
            "o arquivo acabou dentro de um [ … ]",
        ),
        (
            "EOF while parsing a string",
            "o arquivo acabou dentro de um texto",
        ),
        ("EOF while parsing", "o arquivo acabou no meio"),
        (
            "control character (\\u0000-\\u001F) found while parsing a string",
            "caractere de controle dentro de um texto",
        ),
        ("invalid escape", "escape inválido"),
        ("invalid unicode code point", "código unicode inválido"),
        ("invalid number", "número inválido"),
        ("number out of range", "número grande demais"),
        ("trailing characters", "sobrou texto depois do fim"),
        ("trailing comma", "vírgula sobrando"),
        ("key must be a string", "a chave precisa ser um texto"),
        ("duplicate field", "campo repetido"),
        ("duplicate entry with key", "chave repetida"),
        ("unknown field", "campo desconhecido"),
        ("unknown variant", "valor desconhecido"),
        (
            "expected struct Caso",
            "esperava um caso (com nome e pedido)",
        ),
        ("expected struct Suite", "esperava uma suíte (com casos)"),
        ("expected struct Pedido", "esperava um pedido (com url)"),
        (
            "expected struct Espera",
            "esperava o bloco espera (status, json…)",
        ),
        (
            "expected struct RegraJson",
            "esperava uma regra json (caminho e um comparador)",
        ),
        (
            "expected a sequence",
            "esperava uma lista (- item ou [ … ])",
        ),
        ("expected a map", "esperava campos (chave: valor)"),
        ("expected a string", "esperava um texto"),
        ("expected a boolean", "esperava true ou false"),
        ("expected value", "esperava um valor"),
        ("expected u64", "esperava um número inteiro positivo"),
        ("expected u32", "esperava um número inteiro positivo"),
        ("expected usize", "esperava um número inteiro positivo"),
        ("expected f64", "esperava um número"),
        ("expected one of", "os campos aceitos são"),
        ("invalid type: string", "tipo errado: veio um texto"),
        ("invalid type: sequence", "tipo errado: veio uma lista"),
        ("invalid type: map", "tipo errado: vieram campos"),
        ("invalid type: integer", "tipo errado: veio um número"),
        ("invalid type: boolean", "tipo errado: veio true/false"),
        (
            "invalid type: floating point",
            "tipo errado: veio um número",
        ),
        ("invalid type: unit value", "tipo errado: veio vazio"),
        ("invalid type", "tipo errado"),
        (
            "invalid value: integer `-",
            "número negativo não vale aqui: `-",
        ),
        ("invalid value", "valor inválido"),
        ("invalid length", "tamanho errado"),
        ("missing field", "falta o campo"),
        ("expected", "esperava"),
        ("at line", "na linha"),
        ("column", "coluna"),
        (" or ", " ou "),
        (" and ", " e "),
    ];
    pares.sort_by_key(|(de, _)| std::cmp::Reverse(de.len()));
    let mut texto = erro.to_string();
    for (de, para) in pares {
        texto = texto.replace(de, para);
    }
    // O serde_json conta a coluna a partir de 0 no fim do arquivo: começa em 1
    regex::Regex::new(r"coluna 0\b")
        .map(|r| r.replace_all(&texto, "coluna 1").into_owned())
        .unwrap_or(texto)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Lê o exemplo da documentação do módulo; o nome vazio e o repetido são recusados
    #[test]
    fn le_e_valida() {
        let s = ler_texto(
            r#"
nome: Animais
ambientes:
  dev: { base: "http://localhost:3333" }
antes:
  - nome: Login
    pedido: { metodo: POST, url: "{{base}}/sessoes", corpo: { email: a@b } }
    extrair: { token: $.token }
casos:
  - nome: Lista
    pedido: { url: "{{base}}/animais" }
    espera:
      status: 2xx
      json: [ { caminho: $.dados, tipo: array } ]
"#,
            "t.yaml",
        )
        .unwrap();
        assert_eq!(s.casos[0].pedido.metodo, "GET");
        assert_eq!(s.antes[0].extrair["token"], "$.token");
        assert_eq!(s.ambientes["dev"]["base"], "http://localhost:3333");
        let repetido =
            "casos:\n  - { nome: A, pedido: { url: x } }\n  - { nome: A, pedido: { url: y } }";
        assert!(
            ler_texto(repetido, "r.yaml")
                .unwrap_err()
                .contains("nome repetido")
        );
        let campo = "casos:\n  - { nome: A, pedido: { url: x }, esperaa: {} }";
        assert!(
            ler_texto(campo, "c.yaml")
                .unwrap_err()
                .contains("campo desconhecido")
        );
        let status = "casos:\n  - { nome: A, pedido: { url: x }, espera: { status: 2yy } }";
        assert!(ler_texto(status, "s.yaml").unwrap_err().contains("status"));
    }

    // Escrever e ler de novo dá a mesma suíte
    #[test]
    fn ida_e_volta_em_yaml() {
        let mut s = Suite {
            nome: "X".into(),
            ..Default::default()
        };
        s.casos.push(Caso {
            nome: "Um".into(),
            pedido: Pedido {
                url: "http://h/x".into(),
                corpo: Some(serde_json::json!({"a": 1})),
                ..Default::default()
            },
            ..Default::default()
        });
        let texto = escrever(&s).unwrap();
        assert_eq!(ler_texto(&texto, "x").unwrap(), s);
    }

    // QA r1: o que tem de ser erro de suíte (saída 2) na carga, com a linha quando dá
    #[test]
    fn recusas_da_carga() {
        let base = |espera: &str| {
            format!("casos:\n  - nome: A\n    pedido: {{ url: http://x }}\n    espera:\n{espera}\n")
        };
        let erro = |t: &str| ler_texto(t, "s.yaml").unwrap_err();
        // JSONPath inválido aponta a linha da regra
        let e = erro(&base(
            "      json:\n        - { caminho: \"$.[[\", existe: false }",
        ));
        assert!(e.contains("linha 6") && e.contains("[ sem ]"), "{e}");
        let e = erro(&base(
            "      json:\n        - { caminho: \"$.nome[\", igual: 1 }",
        ));
        assert!(e.contains("caminho"), "{e}");
        // Vazio, só espaços e casos: []
        assert!(erro("").contains("vazio"));
        assert!(erro("  \n").contains("vazio"));
        assert!(erro("nome: X\ncasos: []\n").contains("não tem casos"));
        // igual: null é um valor, não "falta o comparador"
        ler_texto(
            &base("      json:\n        - { caminho: $.x, igual: null }"),
            "s.yaml",
        )
        .unwrap();
        // Método com espaço, tipo de esquema que não existe
        let e = erro("casos:\n  - nome: A\n    pedido: { metodo: FOO BAR, url: http://x }\n");
        assert!(e.contains("linha 3") && e.contains("método"), "{e}");
        let e = erro(&base(
            "      esquema: { type: object, properties: { a: { type: banana } } }",
        ));
        assert!(e.contains("banana") && e.contains("linha 5"), "{e}");
        // Mensagens do YAML em português e com linha
        let e = erro("casos:\n  - nome: A\n    pedido: { url: http://x, prazo_ms: -5 }\n");
        assert!(!e.contains("u64") && e.contains("linha"), "{e}");
        // Sem jargão do serde (QA r3)
        let e = erro("casos:\n  - texto solto\n");
        assert!(
            !e.contains("struct") && e.contains("esperava um caso"),
            "{e}"
        );
        // A posição aparece uma vez só (QA r2)
        let e = erro("casos:\n  - nome: A\n    pedido: { url: http://x, stauts: 1 }\n");
        assert_eq!(e.matches("linha 3").count(), 1, "{e}");
        let e = erro("casos:\n\t- nome: A\n");
        assert!(e.contains("linha 2") && e.contains("TAB"), "{e}");
    }
}
// #endregion
