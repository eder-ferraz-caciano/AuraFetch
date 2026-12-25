//! As asserções de um caso: cada uma vira uma linha verde ou vermelha, com o esperado, o
//! obtido e, no corpo, o diff. Funções puras sobre a resposta (testáveis sem rede).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::suite::{Espera, RegraJson};
use crate::modulos::http::envio::Resposta;
use crate::modulos::http::runner::no_caminho;

// #region Tipos
/// O resultado de uma asserção.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Verificacao {
    /// "status", "tempo", "header Content-Type", "json $.id igual"…
    pub descricao: String,
    pub passou: bool,
    pub esperado: String,
    pub obtido: String,
    /// Linhas do diff (- esperado, + obtido) quando o corpo difere.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub diff: Vec<String>,
}

/// A faixa de status aceita.
#[derive(Debug, Clone, PartialEq)]
pub enum Faixa {
    Um(u16),
    Entre(u16, u16),
    Lista(Vec<u16>),
}
// #endregion

// #region Leitura das regras
// 200, "2xx", "200-299" ou [200, 201]
pub fn faixa_de_status(v: &Value) -> Result<Faixa, String> {
    let erro = || format!("status {}: use 200, \"2xx\", \"200-299\" ou [200, 201]", v);
    match v {
        Value::Number(n) => n
            .as_u64()
            .filter(|n| (100..=599).contains(n))
            .map(|n| Faixa::Um(n as u16))
            .ok_or_else(erro),
        Value::String(s) => {
            let s = s.trim().to_ascii_lowercase();
            if let Some(c) = s.strip_suffix("xx")
                && let Ok(d) = c.parse::<u16>()
                && (1..=5).contains(&d)
            {
                return Ok(Faixa::Entre(d * 100, d * 100 + 99));
            }
            if let Some((a, b)) = s.split_once('-')
                && let (Ok(a), Ok(b)) = (a.trim().parse::<u16>(), b.trim().parse::<u16>())
                && a <= b
            {
                return Ok(Faixa::Entre(a, b));
            }
            s.parse::<u16>().map(Faixa::Um).map_err(|_| erro())
        }
        Value::Array(l) => l
            .iter()
            .map(|x| x.as_u64().map(|n| n as u16).ok_or_else(erro))
            .collect::<Result<Vec<_>, _>>()
            .map(Faixa::Lista),
        _ => Err(erro()),
    }
}

// Uma regra JSON precisa de exatamente um comparador
pub fn comparadores(r: &RegraJson) -> Result<(), String> {
    let n = [
        r.igual.is_some(),
        r.diferente.is_some(),
        r.maior.is_some(),
        r.menor.is_some(),
        r.contem.is_some(),
        r.regex.is_some(),
        r.existe.is_some(),
        r.tipo.is_some(),
        r.tamanho.is_some(),
    ]
    .iter()
    .filter(|x| **x)
    .count();
    if r.caminho.trim().is_empty() {
        return Err("regra json sem caminho (ex.: caminho: $.dados[0].id)".into());
    }
    match n {
        1 => {}
        0 => {
            return Err(format!(
                "regra json {}: falta o comparador (igual, diferente, maior, menor, contem, regex, existe, tipo ou tamanho)",
                r.caminho
            ));
        }
        _ => {
            return Err(format!(
                "regra json {}: um comparador por regra (escreva outra regra para o mesmo caminho)",
                r.caminho
            ));
        }
    }
    if let Some(p) = &r.regex {
        regex::Regex::new(p)
            .map_err(|e| format!("regra json {}: regex inválida: {e}", r.caminho))?;
    }
    if let Some(t) = &r.tipo
        && ![
            "string", "number", "integer", "boolean", "object", "array", "null",
        ]
        .contains(&t.as_str())
    {
        return Err(format!(
            "regra json {}: tipo {t} desconhecido (string, number, integer, boolean, object, array ou null)",
            r.caminho
        ));
    }
    Ok(())
}
// #endregion

// #region Avaliação
// Todas as asserções do caso sobre a resposta (o snapshot é feito à parte)
pub fn avaliar(espera: &Espera, r: &Resposta) -> Vec<Verificacao> {
    let mut v = Vec::new();
    let json: Option<Value> = serde_json::from_slice(&r.corpo).ok();
    match &espera.status {
        Some(s) => v.push(status(s, r.status)),
        // Sem status pedido, 4xx e 5xx são falha (como no Runner): um login com a senha
        // errada não passa calado
        None => v.push(Verificacao {
            descricao: "status (padrão)".into(),
            passou: r.status < 400,
            esperado: "< 400".into(),
            obtido: r.status.to_string(),
            diff: Vec::new(),
        }),
    }
    if let Some(max) = espera.tempo_max_ms {
        let ms = r.tempo_us as f64 / 1000.0;
        v.push(Verificacao {
            descricao: "tempo".into(),
            passou: ms <= max as f64,
            esperado: format!("≤ {max} ms"),
            obtido: format!("{ms:.0} ms"),
            diff: Vec::new(),
        });
    }
    for (nome, regra) in &espera.headers {
        v.push(header(nome, regra, &r.headers));
    }
    if let Some(trecho) = &espera.corpo_contem {
        let texto = String::from_utf8_lossy(&r.corpo);
        v.push(Verificacao {
            descricao: "corpo contém".into(),
            passou: texto.contains(trecho.as_str()),
            esperado: trecho.clone(),
            obtido: crate::compartilhado::texto::encurtar(&texto, 300),
            diff: Vec::new(),
        });
    }
    if let Some(esperado) = &espera.corpo_parcial {
        v.push(corpo("corpo (parcial)", esperado, json.as_ref(), false));
    }
    if let Some(esperado) = &espera.corpo_igual {
        v.push(corpo("corpo (igual)", esperado, json.as_ref(), true));
    }
    for regra in &espera.json {
        v.push(regra_json(regra, json.as_ref()));
    }
    if let Some(esquema) = &espera.esquema {
        let erros = match &json {
            Some(j) => super::esquema::validar(esquema, j),
            None => vec!["a resposta não é JSON".into()],
        };
        v.push(Verificacao {
            descricao: "JSON Schema".into(),
            passou: erros.is_empty(),
            esperado: "válido".into(),
            obtido: if erros.is_empty() {
                "válido".into()
            } else {
                erros.join("; ")
            },
            diff: Vec::new(),
        });
    }
    v
}

// O status contra a faixa
fn status(regra: &Value, obtido: u16) -> Verificacao {
    let (passou, esperado) = match faixa_de_status(regra) {
        Ok(Faixa::Um(n)) => (obtido == n, n.to_string()),
        Ok(Faixa::Entre(a, b)) => (
            (a..=b).contains(&obtido),
            if b == a + 99 && a % 100 == 0 {
                format!("{}xx", a / 100)
            } else {
                format!("{a}-{b}")
            },
        ),
        Ok(Faixa::Lista(l)) => (
            l.contains(&obtido),
            l.iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(" ou "),
        ),
        Err(e) => (false, e),
    };
    Verificacao {
        descricao: "status".into(),
        passou,
        esperado,
        obtido: obtido.to_string(),
        diff: Vec::new(),
    }
}

// Um header: texto exato, { contem }, { regex } ou { existe }
fn header(nome: &str, regra: &Value, headers: &[(String, String)]) -> Verificacao {
    let valor = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(nome))
        .map(|(_, v)| v.clone());
    let obtido = valor.clone().unwrap_or_else(|| "(ausente)".into());
    let (passou, esperado) = match regra {
        Value::Object(m) if m.contains_key("contem") => {
            let t = texto(&m["contem"]);
            (
                valor.as_deref().is_some_and(|v| v.contains(&t)),
                format!("contém {t}"),
            )
        }
        Value::Object(m) if m.contains_key("regex") => {
            let p = texto(&m["regex"]);
            let ok = regex::Regex::new(&p)
                .ok()
                .zip(valor.as_deref())
                .is_some_and(|(r, v)| r.is_match(v));
            (ok, format!("casa com /{p}/"))
        }
        Value::Object(m) if m.contains_key("existe") => {
            let quer = m["existe"].as_bool().unwrap_or(true);
            (
                valor.is_some() == quer,
                if quer {
                    "presente".into()
                } else {
                    "ausente".into()
                },
            )
        }
        outro => {
            let t = texto(outro);
            (valor.as_deref() == Some(t.as_str()), t)
        }
    };
    Verificacao {
        descricao: format!("header {nome}"),
        passou,
        esperado,
        obtido,
        diff: Vec::new(),
    }
}

// O corpo JSON igual (total) ou contendo (parcial) o esperado, com diff
fn corpo(descricao: &str, esperado: &Value, obtido: Option<&Value>, total: bool) -> Verificacao {
    let Some(obtido) = obtido else {
        return Verificacao {
            descricao: descricao.into(),
            passou: false,
            esperado: "JSON".into(),
            obtido: "a resposta não é JSON".into(),
            diff: Vec::new(),
        };
    };
    let passou = if total {
        esperado == obtido
    } else {
        contem_json(obtido, esperado)
    };
    // No parcial, o diff compara só as chaves pedidas (o resto da resposta não é ruído)
    let comparado = if total {
        obtido.clone()
    } else {
        recortar(obtido, esperado)
    };
    Verificacao {
        descricao: descricao.into(),
        passou,
        esperado: if total {
            "igual ao esperado".into()
        } else {
            "contém o esperado".into()
        },
        obtido: if passou {
            "ok".into()
        } else {
            "diferente (veja o diff)".into()
        },
        diff: if passou {
            Vec::new()
        } else {
            diff_json(esperado, &comparado)
        },
    }
}

// Uma regra de caminho JSON
fn regra_json(r: &RegraJson, json: Option<&Value>) -> Verificacao {
    let alvo = json.and_then(|j| no_caminho(j, &r.caminho));
    let mostra = |v: Option<&Value>| v.map_or("(não existe)".to_string(), |v| encurtar(v));
    let num = alvo.and_then(Value::as_f64);
    let (nome, passou, esperado) = if let Some(e) = &r.igual {
        ("igual", alvo == Some(e), encurtar(e))
    } else if let Some(e) = &r.diferente {
        (
            "diferente",
            alvo.is_some() && alvo != Some(e),
            format!("≠ {}", encurtar(e)),
        )
    } else if let Some(n) = r.maior {
        ("maior", num.is_some_and(|x| x > n), format!("> {n}"))
    } else if let Some(n) = r.menor {
        ("menor", num.is_some_and(|x| x < n), format!("< {n}"))
    } else if let Some(e) = &r.contem {
        let ok = match (alvo, e) {
            (Some(Value::String(s)), _) => s.contains(&texto(e)),
            (Some(Value::Array(l)), _) => l.iter().any(|x| x == e || contem_json(x, e)),
            (Some(o @ Value::Object(_)), Value::Object(_)) => contem_json(o, e),
            _ => false,
        };
        ("contém", ok, format!("contém {}", encurtar(e)))
    } else if let Some(p) = &r.regex {
        let ok = alvo
            .map(|v| texto(v))
            .zip(regex::Regex::new(p).ok())
            .is_some_and(|(t, re)| re.is_match(&t));
        ("regex", ok, format!("/{p}/"))
    } else if let Some(quer) = r.existe {
        (
            "existe",
            alvo.is_some() == quer,
            if quer {
                "existe".into()
            } else {
                "não existe".into()
            },
        )
    } else if let Some(t) = &r.tipo {
        ("tipo", alvo.is_some_and(|v| tipo_de(v, t)), t.clone())
    } else if let Some(n) = r.tamanho {
        let tam = alvo.and_then(|v| match v {
            Value::Array(l) => Some(l.len()),
            Value::Object(m) => Some(m.len()),
            Value::String(s) => Some(s.chars().count()),
            _ => None,
        });
        ("tamanho", tam == Some(n), format!("tamanho {n}"))
    } else {
        ("?", false, "comparador".into())
    };
    let obtido = if nome == "tipo" {
        alvo.map_or("(não existe)".into(), nome_do_tipo)
    } else if nome == "tamanho" {
        alvo.map_or("(não existe)".into(), |v| match v {
            Value::Array(l) => format!("tamanho {}", l.len()),
            Value::Object(m) => format!("tamanho {}", m.len()),
            Value::String(s) => format!("tamanho {}", s.chars().count()),
            outro => encurtar(outro),
        })
    } else {
        mostra(alvo)
    };
    Verificacao {
        descricao: format!("json {} {nome}", r.caminho),
        passou,
        esperado,
        obtido,
        diff: Vec::new(),
    }
}
// #endregion

// #region Auxiliares
// O JSON `todo` contém `parte`: objetos em parte (recursivo), o resto igual
pub fn contem_json(todo: &Value, parte: &Value) -> bool {
    match (todo, parte) {
        (Value::Object(a), Value::Object(b)) => b
            .iter()
            .all(|(k, v)| a.get(k).is_some_and(|x| contem_json(x, v))),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| contem_json(x, y))
        }
        _ => todo == parte,
    }
}

// Só as chaves de `todo` que aparecem em `molde` (para o diff do parcial)
fn recortar(todo: &Value, molde: &Value) -> Value {
    match (todo, molde) {
        (Value::Object(a), Value::Object(b)) => Value::Object(
            b.keys()
                .filter_map(|k| a.get(k).map(|x| (k.clone(), recortar(x, &b[k]))))
                .collect(),
        ),
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            Value::Array(a.iter().zip(b).map(|(x, y)| recortar(x, y)).collect())
        }
        _ => todo.clone(),
    }
}

// Diff linha a linha do JSON formatado (- esperado, + obtido), só as linhas que mudam e
// duas de contexto
pub fn diff_json(esperado: &Value, obtido: &Value) -> Vec<String> {
    let a = serde_json::to_string_pretty(esperado).unwrap_or_default();
    let b = serde_json::to_string_pretty(obtido).unwrap_or_default();
    let diff = similar::TextDiff::from_lines(&a, &b);
    let mut linhas = Vec::new();
    for grupo in diff.grouped_ops(2) {
        if !linhas.is_empty() {
            linhas.push("  …".to_string());
        }
        for op in grupo {
            for mudanca in diff.iter_changes(&op) {
                let sinal = match mudanca.tag() {
                    similar::ChangeTag::Delete => "-",
                    similar::ChangeTag::Insert => "+",
                    similar::ChangeTag::Equal => " ",
                };
                linhas.push(format!(
                    "{sinal} {}",
                    mudanca.value().trim_end_matches('\n')
                ));
            }
        }
    }
    linhas.truncate(400);
    linhas
}

// O valor como texto (string sem aspas)
fn texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    }
}

// O valor curto para a tela
fn encurtar(v: &Value) -> String {
    crate::compartilhado::texto::encurtar(&v.to_string(), 200)
}

// O valor é do tipo pedido (integer: número sem parte decimal)
pub fn tipo_de(v: &Value, tipo: &str) -> bool {
    match tipo {
        "integer" => v.as_i64().is_some() || v.as_u64().is_some(),
        "number" => v.is_number(),
        outro => nome_do_tipo(v) == outro,
    }
}

// O nome do tipo JSON do valor
fn nome_do_tipo(v: &Value) -> String {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
    .into()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    // Uma resposta JSON de teste
    fn resposta(status: u16, corpo: Value) -> Resposta {
        Resposta {
            status,
            status_texto: String::new(),
            tempo_ms: 12,
            tempo_us: 12_000,
            headers: vec![(
                "Content-Type".into(),
                "application/json; charset=utf-8".into(),
            )],
            content_type: "application/json".into(),
            corpo: serde_json::to_vec(&corpo).unwrap(),
            tipo: "json",
            cortado: false,
        }
    }

    // As faixas de status aceitas e recusadas
    #[test]
    fn faixas_de_status() {
        assert_eq!(faixa_de_status(&json!(201)), Ok(Faixa::Um(201)));
        assert_eq!(faixa_de_status(&json!("2xx")), Ok(Faixa::Entre(200, 299)));
        assert_eq!(
            faixa_de_status(&json!("400-404")),
            Ok(Faixa::Entre(400, 404))
        );
        assert_eq!(
            faixa_de_status(&json!([200, 204])),
            Ok(Faixa::Lista(vec![200, 204]))
        );
        assert!(faixa_de_status(&json!("2yy")).is_err());
        assert!(faixa_de_status(&json!(99)).is_err());
    }

    // Cada comparador, verde e vermelho
    #[test]
    fn comparadores_json() {
        let r = resposta(
            200,
            json!({"dados": [{"id": 7, "nome": "Mimosa"}], "total": 1, "ok": true}),
        );
        let regra = |y: &str| -> RegraJson { serde_yaml::from_str(y).unwrap() };
        let casos = [
            ("{caminho: '$.total', igual: 1}", true),
            ("{caminho: '$.total', igual: 2}", false),
            ("{caminho: '$.total', diferente: 2}", true),
            ("{caminho: '$.total', maior: 0}", true),
            ("{caminho: '$.total', menor: 1}", false),
            ("{caminho: '$.dados[0].nome', contem: Mimo}", true),
            ("{caminho: '$.dados', contem: {id: 7}}", true),
            ("{caminho: '$.dados[0].nome', regex: '^M.+a$'}", true),
            ("{caminho: '$.nada', existe: false}", true),
            ("{caminho: '$.dados', existe: true}", true),
            ("{caminho: '$.dados[0].id', tipo: integer}", true),
            ("{caminho: '$.ok', tipo: string}", false),
            ("{caminho: '$.dados', tamanho: 1}", true),
        ];
        for (y, quer) in casos {
            let espera = Espera {
                json: vec![regra(y)],
                ..Default::default()
            };
            let todas = avaliar(&espera, &r);
            let v = todas.last().unwrap();
            assert_eq!(v.passou, quer, "{y}: {v:?}");
        }
        assert!(
            comparadores(&regra("{caminho: $.a}"))
                .unwrap_err()
                .contains("falta o comparador")
        );
        assert!(
            comparadores(&regra("{caminho: '$.a', igual: 1, maior: 0}"))
                .unwrap_err()
                .contains("um comparador")
        );
        assert!(
            comparadores(&regra("{caminho: '$.a', regex: '('}"))
                .unwrap_err()
                .contains("regex")
        );
    }

    // Status, tempo, header e corpo parcial com diff só do que foi pedido
    #[test]
    fn status_tempo_header_e_corpo() {
        let r = resposta(
            404,
            json!({"erro": "não achei", "codigo": 1, "extra": [1, 2, 3]}),
        );
        let espera: Espera = serde_yaml::from_str(
            "status: 2xx\ntempo_max_ms: 5\nheaders: { content-type: { contem: json } }\ncorpo_parcial: { erro: achei }",
        )
        .unwrap();
        let v = avaliar(&espera, &r);
        assert!(!v[0].passou && v[0].esperado == "2xx" && v[0].obtido == "404");
        assert!(!v[1].passou && v[1].obtido == "12 ms");
        assert!(v[2].passou);
        assert!(!v[3].passou);
        assert!(
            v[3].diff
                .iter()
                .any(|l| l.starts_with("- ") && l.contains("achei"))
        );
        assert!(
            v[3].diff
                .iter()
                .any(|l| l.starts_with("+ ") && l.contains("não achei"))
        );
        assert!(
            !v[3].diff.iter().any(|l| l.contains("extra")),
            "{:?}",
            v[3].diff
        );
    }
}
// #endregion
