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
    /// Objeto/lista vira JSON (com Content-Type); texto vai como está.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corpo: Option<Value>,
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
            prazo_ms: None,
        }
    }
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub igual: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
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

// #region Leitura
// Lê uma suíte (YAML; JSON também é YAML) com a mensagem de erro em português
pub fn ler_texto(texto: &str, origem: &str) -> Result<Suite, String> {
    let suite: Suite = serde_yaml::from_str(texto.strip_prefix('\u{feff}').unwrap_or(texto))
        .map_err(|e| format!("{origem}: {}", traduzir_erro_yaml(&e.to_string())))?;
    validar(&suite).map_err(|e| format!("{origem}: {e}"))?;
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
        format!(
            "{}: {}",
            pasta.display(),
            crate::compartilhado::arquivo::erro(&e)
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
    serde_yaml::to_string(suite).map_err(|e| format!("YAML: {e}"))
}
// #endregion

// #region Validação
// Confere o que o serde não confere: nomes, URL e o status esperado
pub fn validar(suite: &Suite) -> Result<(), String> {
    let todos = suite.antes.iter().chain(&suite.casos).chain(&suite.depois);
    let mut nomes = std::collections::HashSet::new();
    for (i, caso) in todos.enumerate() {
        let quem = if caso.nome.trim().is_empty() {
            format!("caso {}", i + 1)
        } else {
            format!("caso \"{}\"", caso.nome)
        };
        if caso.nome.trim().is_empty() {
            return Err(format!("{quem}: falta o nome."));
        }
        if !nomes.insert(caso.nome.trim().to_string()) {
            return Err(format!(
                "{quem}: nome repetido (cada caso precisa de um nome único, que é o nome do snapshot)."
            ));
        }
        if caso.pedido.url.trim().is_empty() {
            return Err(format!("{quem}: falta a url do pedido."));
        }
        if let Some(s) = &caso.espera.status {
            super::assercoes::faixa_de_status(s).map_err(|e| format!("{quem}: {e}"))?;
        }
        for regra in &caso.espera.json {
            super::assercoes::comparadores(regra).map_err(|e| format!("{quem}: {e}"))?;
        }
    }
    Ok(())
}

// Erros do serde_yaml em português, nos casos comuns
fn traduzir_erro_yaml(erro: &str) -> String {
    let mut texto = erro.to_string();
    for (de, para) in [
        ("unknown field", "campo desconhecido"),
        ("expected one of", "os campos aceitos são"),
        ("missing field", "falta o campo"),
        ("invalid type", "tipo errado"),
        ("expected", "esperava"),
        ("at line", "na linha"),
        ("column", "coluna"),
        (
            "did not find expected key",
            "faltou uma chave (confira a indentação)",
        ),
        (
            "mapping values are not allowed in this context",
            "\":\" fora do lugar (ponha o valor entre aspas)",
        ),
    ] {
        texto = texto.replace(de, para);
    }
    texto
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
}
// #endregion
