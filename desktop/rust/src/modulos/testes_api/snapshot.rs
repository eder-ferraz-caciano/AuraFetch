//! Snapshots: a primeira execução grava a resposta do caso (JSON formatado) ao lado da
//! suíte, em `__snapshots__/<suíte>/<caso>.json`; as seguintes comparam. Campos que mudam
//! a cada chamada (id, datas, tokens) ficam de fora com `ignorar` (por nome de campo).

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::assercoes::{Verificacao, diff_json};

// #region Tipos
/// A pasta dos snapshots, ao lado dos arquivos de suíte (versionada junto).
pub const PASTA: &str = "__snapshots__";

/// Campos ignorados por padrão (mudam a cada chamada).
pub const IGNORADOS: &[&str] = &[
    "id",
    "token",
    "access_token",
    "refresh_token",
    "created_at",
    "updated_at",
    "createdAt",
    "updatedAt",
    "criado_em",
    "atualizado_em",
    "timestamp",
    "data_hora",
];
// #endregion

// #region Comparação
// O arquivo do snapshot de um caso
pub fn arquivo(pasta_da_suite: &Path, suite: &str, caso: &str) -> PathBuf {
    pasta_da_suite
        .join(PASTA)
        .join(nome_seguro(suite))
        .join(format!("{}.json", nome_seguro(caso)))
}

// Compara com o snapshot; sem snapshot (ou `atualizar`), grava e passa
pub fn conferir(arquivo: &Path, obtido: &Value, atualizar: bool) -> Verificacao {
    let limpo = sem_volateis(obtido);
    let existente = std::fs::read_to_string(arquivo)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match existente {
        Some(gravado) if !atualizar => {
            let passou = gravado == limpo;
            Verificacao {
                descricao: "snapshot".into(),
                passou,
                esperado: format!("igual a {}", arquivo.display()),
                obtido: if passou {
                    "igual".into()
                } else {
                    "diferente (aceite para atualizar)".into()
                },
                diff: if passou {
                    Vec::new()
                } else {
                    diff_json(&gravado, &limpo)
                },
            }
        }
        _ => {
            let gravou = gravar(arquivo, &limpo);
            Verificacao {
                descricao: "snapshot".into(),
                passou: gravou.is_ok(),
                esperado: "gravar".into(),
                obtido: match gravou {
                    Ok(()) if atualizar => format!("atualizado em {}", arquivo.display()),
                    Ok(()) => format!("gravado (primeira vez) em {}", arquivo.display()),
                    Err(e) => e,
                },
                diff: Vec::new(),
            }
        }
    }
}

// Grava o snapshot formatado (com a pasta)
pub fn gravar(arquivo: &Path, valor: &Value) -> Result<(), String> {
    if let Some(p) = arquivo.parent() {
        std::fs::create_dir_all(p)
            .map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &p.to_string_lossy()))?;
    }
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())? + "\n";
    std::fs::write(arquivo, texto)
        .map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &arquivo.to_string_lossy()))
}

// O JSON sem os campos voláteis (em qualquer nível)
pub fn sem_volateis(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(k, _)| !IGNORADOS.contains(&k.as_str()))
                .map(|(k, x)| (k.clone(), sem_volateis(x)))
                .collect(),
        ),
        Value::Array(l) => Value::Array(l.iter().map(sem_volateis).collect()),
        outro => outro.clone(),
    }
}

// Um nome que serve de arquivo em qualquer sistema
fn nome_seguro(nome: &str) -> String {
    let s: String = nome
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() { "_".into() } else { s }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    // Grava na primeira; igual passa (id muda e não importa); diferente mostra o diff;
    // atualizar aceita
    #[test]
    fn grava_compara_e_aceita() {
        let pasta = std::env::temp_dir().join(format!("af-snap-{}", std::process::id()));
        std::fs::remove_dir_all(&pasta).ok();
        let a = arquivo(&pasta, "Animais", "Lista/todos");
        assert!(a.ends_with("__snapshots__/Animais/Lista_todos.json"));
        let v1 = json!({"id": 1, "nome": "Mimosa", "peso": 300});
        assert!(conferir(&a, &v1, false).obtido.contains("primeira vez"));
        assert!(conferir(&a, &json!({"id": 99, "nome": "Mimosa", "peso": 300}), false).passou);
        let v3 = json!({"id": 1, "nome": "Mimosa", "peso": 310});
        let r = conferir(&a, &v3, false);
        assert!(!r.passou && r.diff.iter().any(|l| l.contains("310")));
        assert!(conferir(&a, &v3, true).passou);
        assert!(conferir(&a, &v3, false).passou);
        std::fs::remove_dir_all(&pasta).ok();
    }
}
// #endregion
