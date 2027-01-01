//! O histórico das execuções: cada uma num JSON em `<dados>/testes-api/historico/`, com
//! limite (as 200 mais novas). O resultado já vem com os segredos mascarados.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::execucao::Execucao;

// #region Tipos
/// Quantas execuções o histórico guarda.
pub const LIMITE: usize = 200;

/// Uma linha do histórico (sem os detalhes: esses ficam no arquivo da execução).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub arquivo: PathBuf,
    pub inicio: String,
    pub ambiente: String,
    pub suites: Vec<String>,
    pub casos: usize,
    pub passaram: usize,
    /// Casos que falharam mais preparo/limpeza que falharam.
    pub falharam: usize,
    pub duracao_ms: u128,
}
// #endregion

// #region Gravação e leitura
// A pasta do histórico dentro da pasta de dados do app
pub fn pasta_padrao() -> Result<PathBuf, String> {
    Ok(crate::modulos::http::armazenamento::pasta_dados()?
        .join("testes-api")
        .join("historico"))
}

// Grava a execução e apaga as mais antigas que o limite
pub fn gravar(pasta: &Path, e: &Execucao) -> Result<PathBuf, String> {
    std::fs::create_dir_all(pasta)
        .map_err(|x| crate::compartilhado::arquivo::erro_gravacao(&x, &pasta.to_string_lossy()))?;
    let nome = format!(
        "{}-{:04x}.json",
        e.inicio.replace([':', '+'], "-"),
        rand::random::<u16>()
    );
    let arquivo = pasta.join(nome);
    let texto = serde_json::to_string(e).map_err(|x| x.to_string())?;
    std::fs::write(&arquivo, texto).map_err(|x| {
        crate::compartilhado::arquivo::erro_gravacao(&x, &arquivo.to_string_lossy())
    })?;
    let mut todos = arquivos(pasta);
    while todos.len() > LIMITE {
        let velho = todos.remove(0);
        std::fs::remove_file(velho).ok();
    }
    Ok(arquivo)
}

// Os arquivos do histórico, do mais velho ao mais novo
fn arquivos(pasta: &Path) -> Vec<PathBuf> {
    let mut l: Vec<PathBuf> = std::fs::read_dir(pasta)
        .map(|r| {
            r.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect()
        })
        .unwrap_or_default();
    l.sort();
    l
}

// Uma execução do histórico, inteira (para mostrar o resultado de novo)
pub fn ler(arquivo: &Path) -> Result<Execucao, String> {
    let texto =
        std::fs::read_to_string(arquivo).map_err(|e| crate::compartilhado::arquivo::erro(&e))?;
    serde_json::from_str(&texto).map_err(|e| format!("Histórico ilegível: {e}"))
}

// O histórico resumido, o mais novo primeiro (o arquivo ilegível é pulado)
pub fn listar(pasta: &Path) -> Vec<Item> {
    let mut itens = Vec::new();
    for arquivo in arquivos(pasta).into_iter().rev() {
        let Ok(texto) = std::fs::read_to_string(&arquivo) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&texto) else {
            continue;
        };
        let suites = v["suites"].as_array().cloned().unwrap_or_default();
        // As mesmas contas do resumo ([antes]/[depois] fora; se falharem, a execução reprova)
        let t = serde_json::from_value::<super::execucao::Execucao>(v.clone())
            .map(|e| e.totais())
            .unwrap_or_default();
        let casos = t.casos;
        let passaram = t.passaram;
        let falharam = t.falharam + t.preparo_falhas;
        itens.push(Item {
            arquivo,
            inicio: v["inicio"].as_str().unwrap_or("").into(),
            ambiente: v["ambiente"].as_str().unwrap_or("").into(),
            suites: suites
                .iter()
                .filter_map(|s| s["nome"].as_str().map(String::from))
                .collect(),
            casos,
            passaram,
            falharam,
            duracao_ms: v["duracao_ms"].as_u64().unwrap_or(0) as u128,
        });
    }
    itens
}

// O texto de uma linha da lista do histórico
pub fn linha(i: &Item) -> String {
    let quando = i.inicio.get(..16).unwrap_or(&i.inicio).replace('T', " ");
    let marca = if i.falharam == 0 { "✓" } else { "✗" };
    format!(
        "{marca} {quando} · {} · {}/{} ok{}",
        i.suites.join(", "),
        i.passaram,
        i.casos,
        if i.ambiente.is_empty() {
            String::new()
        } else {
            format!(" · {}", i.ambiente)
        }
    )
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::testes_api::execucao::{ResultadoCaso, ResultadoSuite};

    // Grava, lista com as contagens e respeita o limite
    #[test]
    fn grava_lista_e_limita() {
        let pasta = std::env::temp_dir().join(format!("af-hist-{}", std::process::id()));
        std::fs::remove_dir_all(&pasta).ok();
        let e = Execucao {
            inicio: "2026-12-25T03:00:00-03:00".into(),
            ambiente: "dev".into(),
            suites: vec![ResultadoSuite {
                nome: "Animais".into(),
                casos: vec![
                    ResultadoCaso {
                        nome: "a".into(),
                        passou: true,
                        ..Default::default()
                    },
                    ResultadoCaso {
                        nome: "b".into(),
                        ..Default::default()
                    },
                    // QA r3: [antes]/[depois] fora da conta (como no resumo)
                    ResultadoCaso {
                        nome: "prepara".into(),
                        fase: "antes".into(),
                        passou: true,
                        ..Default::default()
                    },
                    ResultadoCaso {
                        nome: "limpa".into(),
                        fase: "depois".into(),
                        passou: true,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        for _ in 0..LIMITE + 3 {
            gravar(&pasta, &e).unwrap();
        }
        let l = listar(&pasta);
        assert_eq!(l.len(), LIMITE);
        assert_eq!((l[0].casos, l[0].falharam), (2, 1));
        assert_eq!(linha(&l[0]), "✗ 2026-12-25 03:00 · Animais · 1/2 ok · dev");
        assert_eq!(ler(&l[0].arquivo).unwrap().suites[0].casos[1].nome, "b");
        std::fs::remove_dir_all(&pasta).ok();
    }
}
// #endregion
