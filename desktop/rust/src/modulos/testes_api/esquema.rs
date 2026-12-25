//! Validação por JSON Schema, no subconjunto que as APIs usam no dia a dia: type (um ou
//! lista), required, properties, additionalProperties (false), items, enum, const,
//! minimum/maximum, minLength/maxLength, minItems/maxItems, pattern, format (email, uuid,
//! date-time, date), nullable, anyOf/oneOf/allOf. O que não conhecemos é ignorado.

use serde_json::Value;

// #region Validação
// Os erros do valor contra o esquema (vazio: válido), cada um com o caminho ($.a[0].b)
pub fn validar(esquema: &Value, valor: &Value) -> Vec<String> {
    let mut erros = Vec::new();
    checar(esquema, valor, "$", &mut erros);
    erros.truncate(30);
    erros
}

// Confere um nó do esquema contra um nó do valor
fn checar(e: &Value, v: &Value, onde: &str, erros: &mut Vec<String>) {
    let Some(e) = e.as_object() else {
        return;
    };
    if v.is_null() && e.get("nullable").and_then(Value::as_bool) == Some(true) {
        return;
    }
    if let Some(t) = e.get("type") {
        let tipos: Vec<&str> = match t {
            Value::String(s) => vec![s.as_str()],
            Value::Array(l) => l.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        if !tipos.is_empty() && !tipos.iter().any(|t| super::assercoes::tipo_de(v, t)) {
            erros.push(format!(
                "{onde}: esperava {}, veio {}",
                tipos.join(" ou "),
                resumo(v)
            ));
            return;
        }
    }
    if let Some(Value::Array(opcoes)) = e.get("enum")
        && !opcoes.contains(v)
    {
        erros.push(format!(
            "{onde}: {} não está entre {}",
            resumo(v),
            Value::Array(opcoes.clone())
        ));
    }
    if let Some(c) = e.get("const")
        && c != v
    {
        erros.push(format!("{onde}: esperava {c}, veio {}", resumo(v)));
    }
    numeros(e, v, onde, erros);
    textos(e, v, onde, erros);
    if let Value::Object(m) = v {
        if let Some(Value::Array(req)) = e.get("required") {
            for campo in req.iter().filter_map(Value::as_str) {
                if !m.contains_key(campo) {
                    erros.push(format!("{onde}: falta o campo obrigatório \"{campo}\""));
                }
            }
        }
        let props = e.get("properties").and_then(Value::as_object);
        if let Some(props) = props {
            for (k, sub) in props {
                if let Some(x) = m.get(k) {
                    checar(sub, x, &format!("{onde}.{k}"), erros);
                }
            }
        }
        if e.get("additionalProperties") == Some(&Value::Bool(false)) {
            for k in m.keys() {
                if !props.is_some_and(|p| p.contains_key(k)) {
                    erros.push(format!(
                        "{onde}: campo \"{k}\" não previsto (additionalProperties: false)"
                    ));
                }
            }
        }
    }
    if let Value::Array(l) = v {
        if let Some(min) = e.get("minItems").and_then(Value::as_u64)
            && (l.len() as u64) < min
        {
            erros.push(format!("{onde}: {} itens, mínimo {min}", l.len()));
        }
        if let Some(max) = e.get("maxItems").and_then(Value::as_u64)
            && (l.len() as u64) > max
        {
            erros.push(format!("{onde}: {} itens, máximo {max}", l.len()));
        }
        if let Some(item) = e.get("items") {
            for (i, x) in l.iter().enumerate() {
                checar(item, x, &format!("{onde}[{i}]"), erros);
            }
        }
    }
    combinacoes(e, v, onde, erros);
}

// minimum, maximum, exclusiveMinimum, exclusiveMaximum
fn numeros(e: &serde_json::Map<String, Value>, v: &Value, onde: &str, erros: &mut Vec<String>) {
    let Some(n) = v.as_f64() else {
        return;
    };
    let lim = |k: &str| e.get(k).and_then(Value::as_f64);
    if let Some(m) = lim("minimum")
        && n < m
    {
        erros.push(format!("{onde}: {n} < mínimo {m}"));
    }
    if let Some(m) = lim("maximum")
        && n > m
    {
        erros.push(format!("{onde}: {n} > máximo {m}"));
    }
    if let Some(m) = lim("exclusiveMinimum")
        && n <= m
    {
        erros.push(format!("{onde}: {n} precisa ser > {m}"));
    }
    if let Some(m) = lim("exclusiveMaximum")
        && n >= m
    {
        erros.push(format!("{onde}: {n} precisa ser < {m}"));
    }
}

// minLength, maxLength, pattern e format
fn textos(e: &serde_json::Map<String, Value>, v: &Value, onde: &str, erros: &mut Vec<String>) {
    let Some(s) = v.as_str() else {
        return;
    };
    let n = s.chars().count() as u64;
    if let Some(m) = e.get("minLength").and_then(Value::as_u64)
        && n < m
    {
        erros.push(format!("{onde}: texto com {n} caracteres, mínimo {m}"));
    }
    if let Some(m) = e.get("maxLength").and_then(Value::as_u64)
        && n > m
    {
        erros.push(format!("{onde}: texto com {n} caracteres, máximo {m}"));
    }
    if let Some(p) = e.get("pattern").and_then(Value::as_str)
        && let Ok(re) = regex::Regex::new(p)
        && !re.is_match(s)
    {
        erros.push(format!(
            "{onde}: \"{}\" não casa com /{p}/",
            crate::compartilhado::texto::encurtar(s, 60)
        ));
    }
    if let Some(f) = e.get("format").and_then(Value::as_str) {
        let padrao = match f {
            "email" => Some(r"^[^@\s]+@[^@\s]+\.[^@\s]+$"),
            "uuid" => Some(
                r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$",
            ),
            "date" => Some(r"^\d{4}-\d{2}-\d{2}$"),
            "date-time" => {
                Some(r"^\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(:\d{2}(\.\d+)?)?(Z|[+-]\d{2}:?\d{2})?$")
            }
            _ => None,
        };
        if let Some(p) = padrao
            && !regex::Regex::new(p).is_ok_and(|re| re.is_match(s))
        {
            erros.push(format!(
                "{onde}: \"{}\" não é {f}",
                crate::compartilhado::texto::encurtar(s, 60)
            ));
        }
    }
}

// allOf (todos), anyOf (algum), oneOf (exatamente um)
fn combinacoes(e: &serde_json::Map<String, Value>, v: &Value, onde: &str, erros: &mut Vec<String>) {
    let validos = |lista: &Vec<Value>| {
        lista
            .iter()
            .filter(|s| {
                let mut x = Vec::new();
                checar(s, v, onde, &mut x);
                x.is_empty()
            })
            .count()
    };
    if let Some(Value::Array(l)) = e.get("allOf") {
        for s in l {
            checar(s, v, onde, erros);
        }
    }
    if let Some(Value::Array(l)) = e.get("anyOf")
        && validos(l) == 0
    {
        erros.push(format!("{onde}: não bate com nenhuma opção do anyOf"));
    }
    if let Some(Value::Array(l)) = e.get("oneOf")
        && validos(l) != 1
    {
        erros.push(format!(
            "{onde}: precisa bater com exatamente uma opção do oneOf"
        ));
    }
}

// O valor resumido para a mensagem
fn resumo(v: &Value) -> String {
    let tipo = match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    };
    format!(
        "{tipo} {}",
        crate::compartilhado::texto::encurtar(&v.to_string(), 60)
    )
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    // Um animal válido passa; cada violação aparece com o caminho
    #[test]
    fn esquema_do_animal() {
        let e = json!({
            "type": "object",
            "required": ["id", "brinco", "peso"],
            "additionalProperties": false,
            "properties": {
                "id": {"type": "integer", "minimum": 1},
                "brinco": {"type": "string", "pattern": "^BR-\\d+$"},
                "peso": {"type": "number", "exclusiveMinimum": 0},
                "sexo": {"enum": ["M", "F"]},
                "email": {"type": "string", "format": "email"},
                "pesagens": {"type": "array", "minItems": 1, "items": {"type": "object", "required": ["kg"]}},
                "pai": {"type": "integer", "nullable": true}
            }
        });
        let ok = json!({"id": 1, "brinco": "BR-10", "peso": 320.5, "sexo": "F", "pesagens": [{"kg": 1}], "pai": null});
        assert!(validar(&e, &ok).is_empty(), "{:?}", validar(&e, &ok));
        let ruim =
            json!({"id": 0, "brinco": "X", "sexo": "Z", "email": "a@", "pesagens": [{}], "cor": 1});
        let erros = validar(&e, &ruim).join("\n");
        for trecho in [
            "falta o campo obrigatório \"peso\"",
            "$.id: 0 < mínimo 1",
            "$.brinco: \"X\" não casa",
            "$.sexo: string \"Z\" não está entre",
            "$.email: \"a@\" não é email",
            "$.pesagens[0]: falta o campo obrigatório \"kg\"",
            "campo \"cor\" não previsto",
        ] {
            assert!(erros.contains(trecho), "faltou {trecho} em:\n{erros}");
        }
        assert!(
            validar(
                &json!({"oneOf": [{"type": "string"}, {"type": "integer"}]}),
                &json!(1.5)
            )[0]
            .contains("oneOf")
        );
    }
}
// #endregion
